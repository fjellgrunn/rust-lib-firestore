use fjell_core::{Reader, Store};
use fjell_http_api::{IdType, Route, Segment};
use fjell_types::{Error, Item, Key, Result, loads};
use http::{Request, Response};
use serde_json::json;
mod support;

fn items() -> Vec<Item> {
    loads(include_str!("../fixtures/items.json")).unwrap()
}
fn route() -> Result<Route> {
    Route::new(vec![
        Segment::new("accounts", "account", IdType::Text)?,
        Segment::new("statements", "statement", IdType::Text)?,
        Segment::new("entries", "entry", IdType::Number)?,
    ])
}
fn response(status: u16, body: &str) -> Result<Response<Vec<u8>>> {
    Ok(Response::builder()
        .status(status)
        .body(body.as_bytes().to_vec())
        .unwrap())
}

#[test]
#[ignore = "run with tests/with-emulator.sh"]
fn real_loopback_storage() -> Result<()> {
    let namespace = support::namespace();
    let entry = &items()[2];
    let other = Key::new("account", "acct-8")?
        .child("statement", "2026-11")?
        .child("entry", 0)?;
    let mut value = entry.data().clone();
    value["key"] = json!(other);
    let foreign = Item::new(value)?;
    let key = entry.key();
    let mut store = emulator(&namespace)?;
    assert!(store.get(key)?.is_none());
    store.create(&foreign)?;
    assert!(store.get(key)?.is_none());
    let mut jobs = vec![];
    for rev in [1, 2] {
        let mut writer = emulator(&namespace)?;
        let row = entry.with_field("revision", json!(rev))?;
        jobs.push(std::thread::spawn(move || match writer.create(&row) {
            Ok(()) => Some(row),
            Err(Error::Duplicate) => None,
            other => panic!("unexpected create outcome {other:?}"),
        }));
    }
    let winners: Vec<_> = jobs.into_iter().filter_map(|j| j.join().unwrap()).collect();
    assert_eq!(winners.len(), 1);
    let winner = &winners[0];
    assert_eq!(store.get(key)?.as_ref(), Some(winner));
    let edited = winner.with_field(
        "details",
        json!({"value":-1.25,"data":[1,true,null,{"x":"ü"}]}),
    )?;
    store.replace(winner, &edited)?;
    assert!(matches!(
        store.replace(winner, winner),
        Err(Error::Conflict)
    ));
    assert!(matches!(store.remove(winner), Err(Error::Conflict)));
    assert_eq!(store.get(key)?.as_ref(), Some(&edited));
    store.remove(&edited)?;
    assert!(store.get(key)?.is_none());
    assert!(matches!(store.remove(&edited), Err(Error::Conflict)));
    assert_eq!(store.get(&other)?, Some(foreign));
    Ok(())
}
use fjell_lib_firestore::Firestore;

fn emulator(namespace: &str) -> Result<impl Store + Send + use<>> {
    Firestore::new("demo-fjell", namespace, route()?, support::send)
}

const NAME: &str = "projects/demo-fjell/databases/(default)/documents/fjell/test/accounts/acct-7/statements/2026-11/entries/0";

#[test]
fn scope_preconditions_and_access_errors() -> Result<()> {
    let row = &items()[2];
    let mut store = Firestore::new("demo-fjell", "test", route()?, |r| {
        assert_eq!(r.method(), http::Method::POST);
        assert_eq!(
            r.uri().to_string(),
            "/v1/projects/demo-fjell/databases/(default)/documents:commit"
        );
        let data: serde_json::Value = serde_json::from_slice(r.body()).unwrap();
        assert_eq!(
            data["writes"][0]["currentDocument"],
            json!({"exists":false})
        );
        let doc = &data["writes"][0]["update"];
        assert_eq!(doc["name"], NAME);
        assert_eq!(
            doc["fields"]["key"]["mapValue"]["fields"]["pk"]["integerValue"],
            "0"
        );
        response(409, r#"{"error":{"status":"ALREADY_EXISTS"}}"#)
    })?;
    assert_eq!(store.document(row.key())?, NAME);
    assert!(matches!(store.create(row), Err(Error::Duplicate)));
    assert!(store.replace(row, &items()[0]).is_err());
    assert!(
        store
            .create(&row.with_field("unsupported", json!([[true]]))?)
            .is_err()
    );
    let mut denied = Firestore::new("demo-fjell", "test", route()?, |_| {
        response(403, "sensitive")
    })?;
    assert!(matches!(denied.get(row.key()), Err(Error::Http(403))));
    assert!(matches!(denied.create(row), Err(Error::Http(403))));
    assert!(Firestore::new("demo-fjell", "../test", route()?, support::send).is_err());
    assert!(Firestore::new("../escape", "test", route()?, support::send).is_err());
    let reserved = Key::new("account", "__foo__")?
        .child("statement", "2026-11")?
        .child("entry", 0)?;
    assert!(store.document(&reserved).is_err());
    Ok(())
}

#[test]
fn changed_update_time_blocks_replace_and_delete() -> Result<()> {
    let row = &items()[2];
    for deleting in [true, false] {
        let mut doc = json!(null);
        let mut calls = 0;
        let mut store = Firestore::new("demo-fjell", "test", route()?, |r: Request<Vec<u8>>| {
            calls += 1;
            match calls {
                1 => {
                    doc = serde_json::from_slice::<serde_json::Value>(r.body()).unwrap()["writes"]
                        [0]["update"]
                        .take();
                    doc["name"] = json!(NAME);
                    doc["updateTime"] = json!("2026-11-01T12:00:00.123456Z");
                    response(200, "")
                }
                2 => {
                    assert_eq!(r.method(), http::Method::GET);
                    response(200, &doc.to_string())
                }
                3 => {
                    assert_eq!(r.method(), http::Method::POST);
                    let data: serde_json::Value = serde_json::from_slice(r.body()).unwrap();
                    let write = &data["writes"][0];
                    assert_eq!(
                        write["currentDocument"],
                        json!({"updateTime":"2026-11-01T12:00:00.123456Z"})
                    );
                    if deleting {
                        assert_eq!(write["delete"], NAME);
                    } else {
                        assert_eq!(write["update"]["name"], NAME);
                        assert_eq!(write["update"]["fields"]["edit"]["stringValue"], "changed");
                    }
                    response(400, r#"{"error":{"status":"FAILED_PRECONDITION"}}"#)
                }
                _ => panic!("unexpected retry"),
            }
        })?;
        store.create(row)?;
        let result = if deleting {
            store.remove(row)
        } else {
            store.replace(row, &row.with_field("edit", json!("changed"))?)
        };
        assert!(matches!(result, Err(Error::Conflict)));
        assert_eq!(calls, 3);
    }
    Ok(())
}

#[test]
fn reject_truncated_or_misrouted_documents() -> Result<()> {
    for bad in ["{}", r#"{"name":"other","fields":{}}"#, "{"] {
        let mut store = Firestore::new("demo-fjell", "test", route()?, |_| response(200, bad))?;
        assert!(matches!(
            store.get(items()[2].key()),
            Err(Error::Invalid(_))
        ));
    }
    let row = &items()[2];
    let mut doc = json!(null);
    let mut store = Firestore::new("demo-fjell", "test", route()?, |r| {
        if r.method() == http::Method::POST {
            doc = serde_json::from_slice::<serde_json::Value>(r.body()).unwrap()["writes"][0]["update"].take();
            doc["name"] = json!(NAME);
            doc["updateTime"] = json!("2026-11-01T12:00:00Z");
            doc["fields"]["key"]["mapValue"]["fields"]["pk"]["integerValue"] = json!("1");
        }
        response(200, &doc.to_string())
    })?;
    store.create(row)?;
    assert!(matches!(store.get(row.key()), Err(Error::Invalid(_))));
    Ok(())
}

#[test]
#[ignore = "run with tests/with-emulator.sh"]
fn concurrent_changes_are_preserved_by_the_service() -> Result<()> {
    let namespace = support::namespace();
    let row = &items()[2];
    let mut observer = emulator(&namespace)?;
    let mut rival = emulator(&namespace)?;
    for deleting in [false, true] {
        observer.create(row)?;
        let winner = row.with_field("revision", json!(25))?;
        let mut triggered = false;
        let mut store = Firestore::new("demo-fjell", &namespace, route()?, |request| {
            if request.method() != http::Method::GET {
                assert!(!triggered);
                // Interleave a real write after the snapshot check and before
                // the mutation reaches the service.
                rival.replace(row, &winner)?;
                triggered = true;
            }
            support::send(request)
        })?;
        let result = if deleting {
            store.remove(row)
        } else {
            store.replace(row, &row.with_field("revision", json!(1))?)
        };
        assert!(matches!(result, Err(Error::Conflict)));
        assert!(triggered);
        assert_eq!(observer.get(row.key())?.as_ref(), Some(&winner));
        observer.remove(&winner)?;
    }
    Ok(())
}
