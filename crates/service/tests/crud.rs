//! The verb frame: a noun's five routes, a change that patches, and a verb the noun does not allow refused as
//! nobody's to make.

use std::sync::{Arc, Mutex};

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use bmo_app_service::{ListPatch, Noun, Patch, Refused, routes};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Clone, Debug, Serialize)]
struct Shelf {
    key: String,
    label: String,
    note: Option<String>,
    tags: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Change {
    #[serde(default)]
    label: Patch<String>,
    #[serde(default)]
    note: Patch<String>,
    #[serde(default)]
    tags: ListPatch<String>,
}

#[derive(Clone, Default)]
struct Store(Arc<Mutex<Vec<Shelf>>>);

struct Anyone;

impl<S: Send + Sync> FromRequestParts<S> for Anyone {
    type Rejection = Refused;

    async fn from_request_parts(_parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self)
    }
}

// A noun that lists, shows, adds and changes, and leaves removal to the frame.
struct Shelves;

impl Noun for Shelves {
    type State = Store;
    type Caller = Anyone;
    type Key = String;
    type Query = Value;
    type Item = Shelf;
    type New = Value;
    type Change = Change;
    type Error = Refused;

    const ONE: &'static str = "shelf";
    const MANY: &'static str = "shelves";

    async fn list(state: &Store, _caller: Anyone, _query: Value) -> Result<Vec<Shelf>, Refused> {
        Ok(state.0.lock().unwrap().clone())
    }

    async fn show(state: &Store, _caller: Anyone, key: String) -> Result<Shelf, Refused> {
        let held = state.0.lock().unwrap();
        held.iter()
            .find(|shelf| shelf.key == key)
            .cloned()
            .ok_or_else(|| Refused::bad_request("no such shelf"))
    }

    async fn add(state: &Store, _caller: Anyone, new: Value) -> Result<Shelf, Refused> {
        let shelf = Shelf {
            key: new["key"].as_str().unwrap_or_default().to_owned(),
            label: new["label"].as_str().unwrap_or_default().to_owned(),
            note: None,
            tags: Vec::new(),
        };
        state.0.lock().unwrap().push(shelf.clone());
        Ok(shelf)
    }

    async fn set(
        state: &Store,
        _caller: Anyone,
        key: String,
        change: Change,
    ) -> Result<Shelf, Refused> {
        let mut held = state.0.lock().unwrap();
        let shelf = held
            .iter_mut()
            .find(|shelf| shelf.key == key)
            .ok_or_else(|| Refused::bad_request("no such shelf"))?;
        change.label.apply_required(&mut shelf.label, "label")?;
        change.note.apply(&mut shelf.note);
        change.tags.apply(&mut shelf.tags);
        Ok(shelf.clone())
    }
}

async fn stand() -> String {
    let app = routes::<Shelves>().with_state(Store::default());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    address
}

async fn call(method: reqwest::Method, url: String, body: Option<Value>) -> (u16, Value) {
    let mut request = reqwest::Client::new().request(method, url);
    if let Some(body) = body {
        request = request
            .header("content-type", "application/json")
            .body(body.to_string());
    }
    let response = request.send().await.expect("the frame answers");
    let status = response.status().as_u16();
    let text = response.text().await.expect("a body");
    (
        status,
        serde_json::from_str(&text).expect("every answer is JSON"),
    )
}

#[tokio::test]
async fn a_change_moves_only_the_fields_it_names_and_says_its_branch() {
    let base = stand().await;
    let (status, _) = call(
        reqwest::Method::POST,
        format!("{base}/shelves"),
        Some(json!({ "key": "s1", "label": "Shelf one" })),
    )
    .await;
    assert_eq!(status, 201);

    let one = format!("{base}/shelves/s1");
    call(
        reqwest::Method::PATCH,
        one.clone(),
        Some(json!({ "note": "kept", "tags": { "add": ["a", "b"] } })),
    )
    .await;
    let (status, changed) = call(
        reqwest::Method::PATCH,
        one.clone(),
        Some(json!({ "tags": { "add": ["c"], "remove": ["a"] } })),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(changed["label"], "Shelf one", "a field left out is kept");
    assert_eq!(changed["note"], "kept");
    assert_eq!(
        changed["tags"],
        json!(["b", "c"]),
        "a list moves by its additions and removals"
    );
    assert_eq!(changed["runningWork"], "run-to-end");

    let (_, cleared) = call(
        reqwest::Method::PATCH,
        one.clone(),
        Some(json!({ "note": null })),
    )
    .await;
    assert_eq!(cleared["note"], Value::Null, "null clears");

    let (status, refused) = call(reqwest::Method::PATCH, one, Some(json!({ "label": null }))).await;
    assert_eq!(
        (status, refused["code"].as_str()),
        (400, Some("bad-request"))
    );
    assert!(refused["next"].is_string());
}

#[tokio::test]
async fn a_verb_the_noun_does_not_allow_is_refused_saying_so() {
    let base = stand().await;
    let (status, refused) = call(reqwest::Method::DELETE, format!("{base}/shelves/s1"), None).await;
    assert_eq!(status, 403);
    assert_eq!(refused["code"], "nobody-may");
    assert_eq!(refused["whoMay"], "nobody");
    assert!(
        refused["error"]
            .as_str()
            .unwrap()
            .contains("remove a shelf")
    );
    assert!(refused["next"].is_string());
}

#[tokio::test]
async fn a_body_out_of_shape_is_a_refusal_in_the_envelope() {
    let base = stand().await;
    let (status, refused) = call(
        reqwest::Method::PATCH,
        format!("{base}/shelves/s1"),
        Some(json!({ "colour": "red" })),
    )
    .await;
    assert_eq!(
        (status, refused["code"].as_str()),
        (400, Some("bad-request"))
    );
}
