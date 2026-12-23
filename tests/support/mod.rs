// Only loopback emulator requests are accepted. No configuration from ambient credentials.
use fjell_types::{Error, Result};
use http::{Request, Response};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub fn namespace() -> String {
    format!(
        "run{}t{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    )
}

pub fn send(request: Request<Vec<u8>>) -> Result<Response<Vec<u8>>> {
    let host = "http://127.0.0.1:8787";
    assert!(request.uri().authority().is_none());
    assert_eq!(
        std::env::var("FIRESTORE_EMULATOR_HOST").as_deref(),
        Ok("127.0.0.1:8787")
    );
    let mut request = request;
    *request.uri_mut() = format!("{host}{}", request.uri()).parse().unwrap();
    let agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .proxy(None)
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .new_agent();
    let mut response = agent
        .run(request)
        .map_err(|e| Error::Backend("test emulator", Box::new(e)))?;
    let body = response
        .body_mut()
        .read_to_vec()
        .map_err(|e| Error::Backend("test emulator", Box::new(e)))?;
    Ok(Response::builder()
        .status(response.status())
        .body(body)
        .unwrap())
}
