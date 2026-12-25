use std::sync::{Arc, Mutex};

use axum::Router;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::get;
use bmo_app_tool::route::{Answer, Handed, Service, answered, holder};
use serde_json::{Map, json};

#[tokio::test]
async fn another_protocol_is_refused_before_the_call_is_answered() {
    let refused = answered(r#"{"protocol":2}"#, |_: Handed| async {
        panic!("a call of another protocol is answered")
    })
    .await;

    assert_eq!(refused, Answer::refusal("protocol 2 is not spoken"));
}

#[test]
fn a_session_naming_no_holder_acts_for_no_one() {
    for text in [
        r#"{"protocol":1}"#,
        r#"{"protocol":1,"session":{"holderName":"  ","labels":1}}"#,
    ] {
        let handed: Handed = serde_json::from_str(text).expect("the call reads");

        assert!(holder(&handed.session).is_err(), "{text}");
    }
}

// A service answering `refusal` to the key and 200 to the old token, keeping the bearers it was sent.
async fn asked_with(refusal: StatusCode) -> (Vec<String>, bool) {
    let bearers = Arc::new(Mutex::new(Vec::new()));
    let seen = bearers.clone();
    let router = Router::new().route(
        "/things",
        get(move |headers: HeaderMap| async move {
            let bearer = headers["authorization"].to_str().expect("text").to_owned();
            seen.lock().expect("unpoisoned").push(bearer.clone());
            match bearer.as_str() {
                "Bearer old" => (StatusCode::OK, "{}"),
                _ => (refusal, r#"{"code":"no","error":"Refused."}"#),
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a port");
    let url = format!("http://{}", listener.local_addr().expect("its address"));
    tokio::spawn(async move { axum::serve(listener, router).await });
    let service = Service {
        name: "sample",
        url: url.clone(),
        bearer: "key".to_owned(),
        old_token: Some("old".to_owned()),
    };

    let answer = service
        .call("tester", "GET", &format!("{url}/things"), Map::new())
        .await;

    let bearers = bearers.lock().expect("unpoisoned").clone();
    (bearers, answer == Ok(json!({})))
}

#[tokio::test]
async fn the_old_token_is_tried_once_after_401_and_403_alone() {
    for refusal in [StatusCode::UNAUTHORIZED, StatusCode::FORBIDDEN] {
        let (bearers, answered) = asked_with(refusal).await;

        assert_eq!(bearers, ["Bearer key", "Bearer old"]);
        assert!(answered);
    }
    let (bearers, answered) = asked_with(StatusCode::INTERNAL_SERVER_ERROR).await;
    assert_eq!(bearers, ["Bearer key"]);
    assert!(!answered);
}
