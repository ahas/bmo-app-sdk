//! The client against a stand-in of the account service's routes.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::Router;
use axum::extract::Query;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Redirect};
use axum::routing::{delete, get, put};
use bmo_app_attach::{Account, Follower, Offer, OwnerChange, Pace};
use serde_json::json;

pub(crate) async fn stand(app: Router) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move { axum::serve(listener, app).await });
    address
}

fn offer() -> Offer {
    Offer {
        name: BTreeMap::from([("en".to_owned(), "Shelf".to_owned())]),
        icon: "i-shelf".to_owned(),
        links: Vec::new(),
        fills: Vec::new(),
        section: None,
        removal: None,
        words: BTreeMap::new(),
    }
}

#[tokio::test]
async fn an_attachment_is_stated_until_answered_and_a_refusal_is_not_asked_again() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counting = calls.clone();
    let app = Router::new().route(
        "/attachments",
        put(move |headers: HeaderMap| {
            let call = counting.fetch_add(1, Ordering::SeqCst);
            async move {
                assert_eq!(headers[header::AUTHORIZATION], "Bearer token");
                assert_eq!(headers["caller-key"], "key");
                match call {
                    0 => StatusCode::SERVICE_UNAVAILABLE,
                    1 => StatusCode::NO_CONTENT,
                    _ => StatusCode::BAD_REQUEST,
                }
            }
        }),
    );
    let account = Account::new(&stand(app).await, "token", "key");
    let pause = Duration::from_millis(1);

    account
        .announce_when_answered("http://127.0.0.1:1", &offer(), pause)
        .await
        .unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 2);

    let refused = account
        .announce_when_answered("http://127.0.0.1:1", &offer(), pause)
        .await;
    assert!(refused.is_err());
    assert_eq!(calls.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn the_key_follows_no_redirect() {
    let elsewhere = Arc::new(AtomicUsize::new(0));
    let reached = elsewhere.clone();
    let other = stand(Router::new().route(
        "/attachments",
        delete(move || {
            reached.fetch_add(1, Ordering::SeqCst);
            async {}
        }),
    ))
    .await;
    let app = Router::new().route(
        "/attachments",
        delete(move || async move {
            Redirect::temporary(&format!("{other}/attachments")).into_response()
        }),
    );

    assert!(
        Account::new(&stand(app).await, "token", "key")
            .withdraw()
            .await
            .is_err()
    );
    assert_eq!(elsewhere.load(Ordering::SeqCst), 0);
}

#[derive(Default)]
struct Kept {
    after: Mutex<i64>,
    applied: Mutex<Vec<String>>,
    failures: AtomicUsize,
}

impl Follower for Kept {
    async fn after(&self) -> Result<i64, String> {
        Ok(*self.after.lock().unwrap())
    }

    async fn apply(&self, record: &OwnerChange) -> Result<(), String> {
        if record.owner == "project:2" && self.failures.load(Ordering::SeqCst) < 2 {
            self.failures.fetch_add(1, Ordering::SeqCst);
            assert_eq!(*self.after.lock().unwrap(), 1, "stopped before the failure");
            return Err("not now".to_owned());
        }
        self.applied.lock().unwrap().push(record.owner.clone());
        Ok(())
    }

    async fn keep(&self, revision: i64) -> Result<(), String> {
        *self.after.lock().unwrap() = revision;
        Ok(())
    }
}

#[tokio::test]
async fn a_record_that_does_not_apply_holds_the_revision_until_it_does() {
    let app = Router::new().route(
        "/owners",
        get(|Query(query): Query<BTreeMap<String, i64>>| async move {
            let record = |id: i64| {
                json!({ "owner": format!("project:{id}"), "name": "n", "room": null, "archived": false,
                        "deleted": false, "revision": id })
            };
            let owners: Vec<_> = (query["after"] + 1..=2).map(record).collect();
            axum::Json(json!({ "owners": owners }))
        }),
    );
    let account = Account::new(&stand(app).await, "token", "key");
    let kept = Kept::default();
    let pace = Pace {
        first: Duration::from_millis(1),
        most: Duration::from_millis(2),
        idle: Duration::from_millis(1),
    };

    let done = async {
        while *kept.after.lock().unwrap() < 2 {
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(10), async {
        tokio::select! {
            _ = account.follow(&kept, pace) => {}
            _ = done => {}
        }
    })
    .await
    .expect("the follow reaches the last record");

    assert_eq!(*kept.applied.lock().unwrap(), ["project:1", "project:2"]);
    assert_eq!(kept.failures.load(Ordering::SeqCst), 2);
}
