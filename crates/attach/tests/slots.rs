//! Who fills a slot, against a stand-in of the list of attachments.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use axum::Router;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::get;
use bmo_app_attach::{Account, Slots};
use serde_json::json;

use crate::account::stand;

const SLOT: &str = "common/agenda";

fn filler(service: &str) -> serde_json::Value {
    json!({
        "service": service, "address": "http://127.0.0.1:1", "name": { "en": service }, "icon": "i",
        "fills": [{ "slot": SLOT }],
    })
}

/// A list that answers one filler pair first, then none, then fails.
async fn slots(reused: Duration) -> Slots {
    let calls = Arc::new(AtomicUsize::new(0));
    let app = Router::new().route(
        "/attachments",
        get(move || {
            let call = calls.fetch_add(1, Ordering::SeqCst);
            async move {
                match call {
                    0 => axum::Json(json!({ "attachments": [filler("svc-b"), filler("svc-a")] }))
                        .into_response(),
                    1 => axum::Json(json!({ "attachments": [] })).into_response(),
                    _ => StatusCode::SERVICE_UNAVAILABLE.into_response(),
                }
            }
        }),
    );
    Slots::new(Account::new(&stand(app).await, "token", "key")).reusing(reused)
}

#[tokio::test]
async fn two_fillers_answer_the_first_by_name_and_one_gone_answers_none() {
    let fresh = slots(Duration::ZERO).await;
    assert_eq!(fresh.first(SLOT).await.unwrap().unwrap().service, "svc-a");
    assert_eq!(fresh.first(SLOT).await.unwrap(), None);
}

#[tokio::test]
async fn a_list_is_reused_and_stands_while_the_account_service_does_not_answer() {
    let reusing = slots(Duration::from_secs(3600)).await;
    assert_eq!(reusing.all(SLOT).await.unwrap().len(), 2);
    assert_eq!(reusing.all(SLOT).await.unwrap().len(), 2);

    let stale = slots(Duration::ZERO).await;
    assert_eq!(stale.all(SLOT).await.unwrap().len(), 2);
    assert_eq!(stale.all(SLOT).await.unwrap().len(), 0);
    assert_eq!(
        stale.all(SLOT).await.unwrap().len(),
        0,
        "the last list read"
    );

    let never = Slots::new(Account::new("http://127.0.0.1:1", "token", "key"));
    assert!(never.all(SLOT).await.is_err());
}
