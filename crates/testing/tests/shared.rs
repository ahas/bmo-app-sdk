use axum::Router;
use axum::http::StatusCode;
use axum::routing::get;
use bmo_app_testing::{Account, call_takes_the_address, call_takes_the_socket};
use serde_json::{Value, json};

fn road(said: &'static str) -> Router {
    Router::new().route("/health", get(move || async move { said }))
}

async fn asked(base: String) -> Vec<String> {
    let client = bmo_app_transport::client(&base).expect("a client");
    let answered = client.get(format!("{base}/health")).send().await;
    vec![answered.expect("answered").text().await.expect("its text")]
}

#[tokio::test]
async fn a_call_takes_the_socket_beside_a_port_and_else_the_address() {
    call_takes_the_socket(road, asked).await;
    call_takes_the_address(road, asked).await;
}

async fn check(account: &Account, key: &str, asker: Option<&str>) -> (StatusCode, Value) {
    let mut request = reqwest::Client::new()
        .post(format!("{}/callers/check", account.address))
        .json(&json!({ "key": key, "relation": "viewer", "object": "sample/thing:1" }));
    if let Some(asker) = asker {
        request = request.header("caller-key", asker);
    }
    let answer = request.send().await.expect("answered");
    let status = StatusCode::from_u16(answer.status().as_u16()).expect("a status");
    (status, answer.json().await.unwrap_or(Value::Null))
}

#[tokio::test]
async fn the_stand_in_allows_what_was_declared_and_nothing_else() {
    let account = Account::stand_also(&[("key", "sample")], |_, subject| subject == "asked").await;
    assert_eq!(check(&account, "key", None).await.1["holds"], false);
    reqwest::Client::new()
        .put(format!("{}/relations/designed", account.address))
        .json(&json!({ "relations": [{ "subject": "asked", "relation": "editor", "object": "sample/thing:*" }] }))
        .send()
        .await
        .expect("declared");

    assert_eq!(check(&account, "key", None).await.1["holds"], true);
    assert_eq!(
        check(&account, "other", None).await.1,
        json!({ "caller": null, "holds": false })
    );
    account.answer_keyed(StatusCode::BAD_GATEWAY);
    assert_eq!(
        check(&account, "key", Some("own")).await.0,
        StatusCode::BAD_GATEWAY
    );
    assert_eq!(account.checks().len(), 4);
}
