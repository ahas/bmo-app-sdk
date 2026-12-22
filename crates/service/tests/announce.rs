//! A service's `[attach]` alone states its attachment as it serves.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Json;
use axum::http::HeaderMap;
use axum::routing::put;
use bmo_app_service::announce;
use serde_json::{Value, json};

use crate::support;

const MANIFEST: &str = r#"
app = 1
name = "qa-shelf"
namespace = "shelf"
description = "A shelf kept for a test"
env_prefix = "QA_SHELF"
deploy_root = "~/.local/share/qa-shelf"
data_root = "~/.local/share/bmo/data"
service_port = 7570

[attach]
name = { en = "Shelf" }
icon = "i-shelf"

[[attach.links]]
kind = "book"
name = { en = "Book" }
icon = "i-book"
tab = true
"#;

#[tokio::test]
async fn the_manifest_alone_states_the_attachment() {
    let seen = Arc::new(Mutex::new(Vec::<(String, Value)>::new()));
    let taking = seen.clone();
    let app = axum::Router::new().route(
        "/attachments",
        put(move |headers: HeaderMap, Json(body): Json<Value>| {
            let taking = taking.clone();
            async move {
                let key = headers["caller-key"].to_str().unwrap().to_owned();
                taking.lock().unwrap().push((key, body));
            }
        }),
    );
    let accounts = support::stand(app).await;
    let root = std::env::temp_dir().join(format!("qa-announce-{}", std::process::id()));
    std::fs::create_dir_all(root.join("env/identity")).unwrap();
    let manifest = root.join("bmo-app.toml");
    std::fs::write(&manifest, MANIFEST).unwrap();
    let listening = "0.0.0.0:7570".parse().unwrap();
    let pause = Duration::from_millis(1);

    announce(&manifest, &root, listening, pause).await.unwrap();
    assert!(seen.lock().unwrap().is_empty(), "no account service named");

    std::fs::write(
        root.join("env/web.env"),
        format!("WEB_ADDRESS={accounts}\nWEB_TOKEN=server-token\n"),
    )
    .unwrap();
    std::fs::write(root.join("env/identity/shelf.token"), "sk-shelf\n").unwrap();
    announce(&manifest, &root, listening, pause).await.unwrap();
    std::fs::remove_dir_all(&root).unwrap();

    assert_eq!(
        *seen.lock().unwrap(),
        vec![(
            "sk-shelf".to_owned(),
            json!({
                "address": "http://127.0.0.1:7570",
                "name": { "en": "Shelf" },
                "icon": "i-shelf",
                "links": [{ "kind": "book", "name": { "en": "Book" }, "icon": "i-book", "tab": true }],
            })
        )]
    );
}
