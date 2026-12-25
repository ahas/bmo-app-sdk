use std::fmt;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use bmo_app_client::{CallError, Calls, Retried, ServiceCode, WireError};
use schemars::JsonSchema;
use schemars::generate::SchemaGenerator;
use serde::Deserialize;
use serde_json::Value;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum Code {
    Forbidden,
}

impl fmt::Display for Code {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str("forbidden")
    }
}

impl ServiceCode for Code {
    const SERVICE: &'static str = "the sample service";
}

static RETRIED: Retried = Retried::new("sample: asked again under the old token");

// One call of a service answering `status` and `body` to every bearer but the old one, with the bearers sent.
async fn called(
    status: StatusCode,
    body: &'static str,
) -> (Vec<String>, Result<Value, CallError<Code>>) {
    let bearers = Arc::new(Mutex::new(Vec::new()));
    let seen = bearers.clone();
    let router = Router::new().route(
        "/things/{key}",
        get(move |headers: HeaderMap| async move {
            let bearer = headers["authorization"].to_str().expect("text").to_owned();
            seen.lock().expect("unpoisoned").push(bearer.clone());
            match bearer.as_str() {
                "Bearer old" => (StatusCode::OK, "1"),
                _ => (status, body),
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a port");
    let base = format!("http://{}", listener.local_addr().expect("its address"));
    tokio::spawn(async move { axum::serve(listener, router).await });
    let calls: Calls<Code> = Calls::new(&base, Some("key".to_owned()), reqwest::Client::new())
        .expect("the address reads")
        .with_fallback(Some("old".to_owned()), Some(&RETRIED));

    let answer = calls.get(&["things", "a/b"]).await;

    let bearers = bearers.lock().expect("unpoisoned").clone();
    (bearers, answer)
}

#[tokio::test]
async fn the_call_is_made_again_once_and_only_on_401_or_403() {
    for status in [StatusCode::UNAUTHORIZED, StatusCode::FORBIDDEN] {
        let (bearers, answer) = called(status, "").await;

        assert_eq!(bearers, ["Bearer key", "Bearer old"]);
        assert!(answer.is_ok());
    }
    let (bearers, answer) = called(
        StatusCode::NOT_FOUND,
        r#"{"code":"forbidden","error":"No."}"#,
    )
    .await;
    assert_eq!(bearers, ["Bearer key"]);
    let why = answer.expect_err("a refusal");
    assert_eq!(
        why.to_string(),
        "the sample service answered 404: No. (forbidden)"
    );
    assert!(why.wire().is_some());
}

#[tokio::test]
async fn a_body_that_is_neither_the_answer_nor_the_error_shape_is_unreadable() {
    for status in [StatusCode::OK, StatusCode::BAD_GATEWAY] {
        let (_, answer) = called(status, "<html>").await;

        assert!(
            matches!(answer, Err(CallError::Unreadable { .. })),
            "{status}"
        );
    }
}

#[test]
fn the_error_shape_stands_in_a_document_as_error() {
    let mut generator = SchemaGenerator::default();

    let schema = generator.subschema_for::<WireError<Code>>();

    assert_eq!(schema.to_value()["$ref"], "#/$defs/Error");
}
