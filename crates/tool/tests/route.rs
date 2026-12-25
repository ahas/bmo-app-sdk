use std::sync::{Arc, Mutex};

use axum::Router;
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{get, post};
use bmo_app_tool::route::{Answer, Handed, Service, Session, Unit, answered, holder, service};
use serde_json::{Map, Value, json};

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

#[tokio::test]
async fn a_refusal_says_who_may_and_what_next() {
    let router = Router::new().route(
        "/things",
        get(|| async {
            let refusal = r#"{"code":"not-yours","error":"Refused.","whoMay":"the owner","next":"Ask them."}"#;
            (StatusCode::FORBIDDEN, refusal)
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
        old_token: None,
    };

    let answer = service
        .call("tester", "GET", &format!("{url}/things"), Map::new())
        .await;

    assert_eq!(
        answer,
        Err("Refused. Who may: the owner. Next: Ask them. (not-yours)".to_owned())
    );
}

// A service taking `taken` alone, keeping the bearer and body of each call.
async fn drafted(taken: &'static str) -> (Vec<(String, String)>, Result<Value, String>) {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let seen = calls.clone();
    let router = Router::new().route(
        "/things",
        post(move |headers: HeaderMap, body: String| async move {
            let bearer = headers["authorization"].to_str().expect("text").to_owned();
            seen.lock()
                .expect("unpoisoned")
                .push((bearer.clone(), body));
            if bearer == taken {
                (StatusCode::OK, "{}")
            } else {
                (StatusCode::FORBIDDEN, r#"{"code":"no","error":"Refused."}"#)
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
        bearer: "new-key".to_owned(),
        old_token: Some("old-token".to_owned()),
    };
    let draft = Map::from_iter([("first".to_owned(), json!("2026-11-20"))]);

    let answer = service
        .call("tester", "POST", &format!("{url}/things"), draft)
        .await;

    let calls = calls.lock().expect("unpoisoned").clone();
    (calls, answer)
}

#[tokio::test]
async fn the_retry_carries_the_same_body_and_a_second_refusal_stands() {
    let body = r#"{"first":"2026-11-20"}"#.to_owned();
    let both = [
        ("Bearer new-key".to_owned(), body.clone()),
        ("Bearer old-token".to_owned(), body),
    ];

    let (calls, answer) = drafted("Bearer old-token").await;
    assert_eq!(calls, both);
    assert_eq!(answer, Ok(json!({})));

    let (calls, answer) = drafted("Bearer neither").await;
    assert_eq!(calls, both);
    let why = answer.expect_err("the refusal stands");
    assert!(
        !why.contains("new-key") && !why.contains("old-token"),
        "{why}"
    );
}

const UNIT: Unit = Unit {
    name: "sample",
    env_file: "env/sample.env",
    address_variable: "SAMPLE_ADDRESS",
    token_variable: "SAMPLE_TOKEN",
};

#[test]
fn the_key_goes_first_and_the_token_stands_behind_it_only_where_it_differs() {
    let root = std::env::temp_dir().join(format!("bmo-app-tool-{}", std::process::id()));
    std::fs::create_dir_all(root.join("env/identity")).expect("a scratch folder");
    let mut session: Session = Session::default();
    session
        .variables
        .insert("BMO_DATA_DIR".to_owned(), root.display().to_string());
    let chosen = |key: Option<&str>, token: &str| {
        let env = format!("SAMPLE_ADDRESS=http://127.0.0.1:80/\nSAMPLE_TOKEN={token}\n");
        std::fs::write(root.join("env/sample.env"), env).expect("the env file");
        let key_file = root.join("env/identity/agency.token");
        match key {
            Some(key) => std::fs::write(&key_file, key).expect("the key file"),
            None => _ = std::fs::remove_file(&key_file),
        }
        service(&session, &UNIT).map(|service| (service.bearer, service.old_token))
    };
    let pair = |bearer: &str, old: Option<&str>| Ok((bearer.to_owned(), old.map(str::to_owned)));

    assert_eq!(chosen(Some("key\n"), "token"), pair("key", Some("token")));
    assert_eq!(chosen(Some("same"), "same"), pair("same", None));
    assert_eq!(chosen(None, "token"), pair("token", None));
    assert!(chosen(Some(" "), "token").is_err());
    assert!(chosen(None, "").is_err());
    let key_file = root.join("env/identity/agency.token");
    std::fs::create_dir(&key_file).expect("a key that cannot be read");
    let why = service(&session, &UNIT).expect_err("the token does not take its place");
    assert!(why.contains("cannot be read"), "{why}");
    assert!(service(&Session::<()>::default(), &UNIT).is_err());
    std::fs::remove_file(root.join("env/sample.env")).expect("the env file goes");
    std::fs::create_dir(root.join("env/sample.env")).expect("an env file that cannot be read");
    let why = service(&session, &UNIT).expect_err("an unreadable file is not an empty one");
    assert!(
        why.contains("sample.env") && why.contains("cannot be read"),
        "{why}"
    );

    std::fs::remove_dir_all(&root).expect("the scratch folder goes");
}
