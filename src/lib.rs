//! Fjell Items in Firestore with create-only documents and guarded writes.
#![forbid(unsafe_code)]

use fjell_core::{Reader, Store};
use fjell_http_api::Route;
use fjell_types::{Error, Item, Key, Result, check, kind};
use fjell_validation::{same_identity, validate_result};
use http::{Method, Request, Response};

use serde_json::{Map, Value, json};

/// Firestore REST store for one document route in the default database.
/// Provide a trusted transport that binds relative requests to firestore.googleapis.com.
pub struct Firestore<F> {
    commit: String,
    prefix: String,
    route: Route,
    send: F,
}

fn reserved(s: &str) -> bool {
    s.starts_with("__") && s.ends_with("__")
}

impl<F: FnMut(Request<Vec<u8>>) -> Result<Response<Vec<u8>>>> Firestore<F> {
    pub fn new(project: &str, namespace: &str, route: Route, send: F) -> Result<Self> {
        kind(namespace)?;
        check(
            (6..=30).contains(&project.len())
                && project.as_bytes()[0].is_ascii_lowercase()
                && !project.ends_with('-')
                && project
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
            "invalid project id",
        )?;
        Ok(Self {
            commit: format!("/v1/projects/{project}/databases/(default)/documents:commit"),
            prefix: format!("projects/{project}/databases/(default)/documents/fjell/{namespace}"),
            route,
            send,
        })
    }

    /// Full document name, independent of the RPC transport.
    pub fn document(&self, key: &Key) -> Result<String> {
        let path = self.route.path(key)?;
        check(!path.split('/').any(reserved), "reserved document segment")?;
        Ok(format!("{}{path}", self.prefix))
    }
    fn read(&mut self, key: &Key) -> Result<Option<(Item, String)>> {
        let name = self.document(key)?;
        let response = (self.send)(request(Method::GET, format!("/v1/{name}"), vec![])?)?;
        match response.status().as_u16() {
            404 => return Ok(None),
            200 => (),
            status => return Err(Error::Http(status)),
        }
        let doc: Value = serde_json::from_slice(response.body())
            .map_err(|_| Error::Invalid("invalid document"))?;
        check(doc["name"] == name, "document name mismatch")?;
        let time = doc["updateTime"]
            .as_str()
            .filter(|t| {
                (20..=30).contains(&t.len())
                    && t.ends_with('Z')
                    && t.as_bytes()[10] == b'T'
                    && t.bytes()
                        .all(|b| b.is_ascii_digit() || b"-:.TZ".contains(&b))
            })
            .ok_or(Error::Invalid("invalid document update time"))?;
        let item = Item::new(decode_fields(&doc["fields"], 0)?)?;
        validate_result(key, Some(&item))?;
        Ok(Some((item, time.to_string())))
    }
    fn change(&mut self, expected: Option<&Item>, value: Option<&Item>) -> Result<()> {
        let key = expected
            .or(value)
            .ok_or(Error::Invalid("missing item"))?
            .key();
        let name = self.document(key)?;
        let condition = if let Some(old) = expected {
            let (actual, time) = self.read(key)?.ok_or(Error::Conflict)?;
            if &actual != old {
                return Err(Error::Conflict);
            }
            json!({"updateTime":time})
        } else {
            json!({"exists":false})
        };
        // Use one atomic commit. The updateTime is a typed JSON precondition,
        // independent of how an HTTP gateway parses nested query parameters.
        let write = match value {
            Some(item) => {
                json!({"update":{"name":name,"fields":encode_fields(item.data(),0)?},"currentDocument":condition})
            }
            None => json!({"delete":name,"currentDocument":condition}),
        };
        let body = json!({"writes":[write]}).to_string().into_bytes();
        let response = (self.send)(request(Method::POST, self.commit.clone(), body)?)?;
        let status = response.status().as_u16();
        if matches!(status, 200 | 204) {
            return Ok(());
        }
        // Only the Firestore precondition failure identifies a rejected mutation.
        // Permission errors, unavailable service and unrelated aborts must propagate.
        let error = serde_json::from_slice::<Value>(response.body()).unwrap_or(Value::Null);
        match (expected, status, error["error"]["status"].as_str()) {
            (None, 409, Some("ALREADY_EXISTS")) => Err(Error::Duplicate),
            (Some(_), 404, _)
            | (Some(_), 400 | 409 | 412, Some("FAILED_PRECONDITION" | "ABORTED")) => {
                Err(Error::Conflict)
            }
            _ => Err(Error::Http(status)),
        }
    }
}
fn request(method: Method, path: String, body: Vec<u8>) -> Result<Request<Vec<u8>>> {
    Request::builder()
        .method(method)
        .uri(path)
        .header("Content-Type", "application/json")
        .body(body)
        .map_err(|_| Error::Invalid("invalid Firestore request"))
}
impl<F: FnMut(Request<Vec<u8>>) -> Result<Response<Vec<u8>>>> Reader for Firestore<F> {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        Ok(self.read(key)?.map(|(item, _)| item))
    }
}
impl<F: FnMut(Request<Vec<u8>>) -> Result<Response<Vec<u8>>>> Store for Firestore<F> {
    fn create(&mut self, item: &Item) -> Result<()> {
        self.change(None, Some(item))
    }
    fn replace(&mut self, expected: &Item, next: &Item) -> Result<()> {
        same_identity(expected, next)?;
        self.change(Some(expected), Some(next))
    }
    fn remove(&mut self, expected: &Item) -> Result<()> {
        self.change(Some(expected), None)
    }
}

type Fields = Map<String, Value>;
fn field_name(k: &str) -> Result<()> {
    check(
        !k.is_empty() && k.len() <= 1500 && !reserved(k),
        "invalid Firestore field name",
    )
}
fn encode_fields(data: &Value, depth: u8) -> Result<Fields> {
    data.as_object()
        .ok_or(Error::Invalid("expected field map"))?
        .iter()
        .map(|(k, v)| {
            field_name(k)?;
            Ok((k.clone(), encode(v, depth + 1)?))
        })
        .collect()
}
fn encode(value: &Value, depth: u8) -> Result<Value> {
    check(depth <= 20, "document too deep")?;
    Ok(match value {
        Value::Null => json!({"nullValue":null}),
        Value::Bool(b) => json!({"booleanValue":b}),
        Value::Number(n) if n.is_f64() => json!({"doubleValue":n}),
        Value::Number(n) => json!({"integerValue":n.to_string()}),
        Value::String(s) => json!({"stringValue":s}),
        Value::Object(_) => json!({"mapValue":{"fields":encode_fields(value,depth)?}}),
        Value::Array(a) => {
            check(
                !a.iter().any(Value::is_array),
                "nested arrays are unsupported",
            )?;
            let values = a
                .iter()
                .map(|v| encode(v, depth + 1))
                .collect::<Result<Vec<_>>>()?;
            json!({"arrayValue":{"values":values}})
        }
    })
}
fn decode_fields(fields: &Value, depth: u8) -> Result<Value> {
    let mut out = Fields::new();
    for (k, v) in fields
        .as_object()
        .ok_or(Error::Invalid("invalid Firestore map"))?
    {
        field_name(k)?;
        out.insert(k.clone(), decode(v, depth + 1)?);
    }
    Ok(Value::Object(out))
}
fn decode(value: &Value, depth: u8) -> Result<Value> {
    check(depth <= 20, "document too deep")?;
    let obj = value
        .as_object()
        .filter(|o| o.len() == 1)
        .ok_or(Error::Invalid("expected a single Firestore value"))?;
    let (tag, v) = obj
        .iter()
        .next()
        .ok_or(Error::Invalid("empty Firestore value"))?;
    match tag.as_str() {
        "nullValue" if v.is_null() || v == "NULL_VALUE" => Ok(Value::Null),
        "booleanValue" if v.is_boolean() => Ok(v.clone()),
        "stringValue" if v.is_string() => Ok(v.clone()),
        "integerValue" => v
            .as_str()
            .and_then(|x| x.parse::<i64>().ok().filter(|n| n.to_string() == x))
            .map(|x| json!(x))
            .ok_or(Error::Invalid("invalid Firestore integer")),
        "doubleValue" if v.is_number() => Ok(json!(
            v.as_f64()
                .ok_or(Error::Invalid("invalid Firestore number"))?
        )),
        "mapValue" if v.as_object().is_some_and(Map::is_empty) => Ok(json!({})),
        "mapValue" if v.as_object().is_some_and(|m| m.len() == 1) => {
            decode_fields(&v["fields"], depth)
        }
        "arrayValue" if v.as_object().is_some_and(Map::is_empty) => Ok(json!([])),
        "arrayValue" if v.as_object().is_some_and(|m| m.len() == 1) => {
            let a = v["values"]
                .as_array()
                .ok_or(Error::Invalid("invalid Firestore array"))?;
            let values = a
                .iter()
                .map(|x| decode(x, depth + 1))
                .collect::<Result<Vec<_>>>()?;
            check(
                !values.iter().any(Value::is_array),
                "nested arrays are unsupported",
            )?;
            Ok(Value::Array(values))
        }
        _ => Err(Error::Invalid("unsupported Firestore value")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codecs_preserve_supported_types_and_reject_ambiguous_values() -> Result<()> {
        let doc = json!({"empty":{},"list":[],"data":[null,3.5,-7,true,"Δ",{"inner":[1]}]});
        assert_eq!(
            decode_fields(&Value::Object(encode_fields(&doc, 0)?), 0)?,
            doc
        );
        assert_eq!(decode(&json!({"arrayValue":{}}), 0)?, json!([]));
        assert_eq!(decode(&json!({"mapValue":{}}), 0)?, json!({}));
        for bad in [
            json!({"integerValue":"01"}),
            json!({"booleanValue":0}),
            json!({"stringValue":"a","integerValue":"4"}),
            json!({"timestampValue":"2026-01-02T00:00:00Z"}),
            json!({"arrayValue":{"values":[{"arrayValue":{}}]}}),
            json!({"mapValue":{"unknown":true}}),
        ] {
            assert!(decode(&bad, 0).is_err());
        }
        assert!(encode(&json!({"__x__":"a"}), 0).is_err());
        assert!(encode(&json!([[1]]), 0).is_err());
        assert!(encode(&json!({"a":true}), 20).is_err());
        Ok(())
    }
}
