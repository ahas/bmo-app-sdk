//! The branch running work takes as the service stops, and the change answer that names it.

use std::time::Duration;

use axum::routing::get;
use bmo_app_service::{Changed, RunningWork, serve_as_until};
use serde_json::json;
use tokio::sync::oneshot;

// A service whose one route answers once `release` is sent, stopped by `stop`; what serving returned is sent back.
async fn stand(
    running_work: RunningWork,
) -> (
    String,
    oneshot::Sender<()>,
    oneshot::Sender<()>,
    oneshot::Receiver<()>,
    tokio::sync::mpsc::Receiver<()>,
) {
    let (release, released) = oneshot::channel::<()>();
    let released = std::sync::Arc::new(tokio::sync::Mutex::new(Some(released)));
    let (entered, entered_seen) = tokio::sync::mpsc::channel::<()>(1);
    let app = axum::Router::new().route(
        "/slow",
        get(move || {
            let released = released.clone();
            let entered = entered.clone();
            async move {
                let _ = entered.send(()).await;
                if let Some(released) = released.lock().await.take() {
                    let _ = released.await;
                }
                "done"
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}/slow", listener.local_addr().unwrap());
    let (stop, stopped) = oneshot::channel::<()>();
    let (ended, ended_seen) = oneshot::channel::<()>();
    tokio::spawn(async move {
        let _ = serve_as_until(listener, app, running_work, async {
            let _ = stopped.await;
        })
        .await;
        let _ = ended.send(());
    });
    (address, release, stop, ended_seen, entered_seen)
}

#[tokio::test]
async fn run_to_the_end_finishes_the_answer_under_way() {
    let (address, release, stop, ended, mut entered) = stand(RunningWork::RunToEnd).await;
    let call = tokio::spawn(async move { reqwest::get(address).await.map(|_| ()) });
    entered.recv().await.expect("the call is under way");
    stop.send(()).unwrap();
    release.send(()).unwrap();
    assert!(
        call.await.unwrap().is_ok(),
        "the answer under way left whole"
    );
    tokio::time::timeout(Duration::from_secs(5), ended)
        .await
        .expect("serving ends once the answer left")
        .unwrap();
}

#[tokio::test]
async fn stop_ends_at_once_with_work_still_held() {
    let (address, _release, stop, ended, mut entered) = stand(RunningWork::Stop).await;
    let _call = tokio::spawn(async move { reqwest::get(address).await.map(|_| ()) });
    entered.recv().await.expect("the call is under way");
    stop.send(()).unwrap();
    tokio::time::timeout(Duration::from_secs(5), ended)
        .await
        .expect("serving ends without waiting on the held answer")
        .unwrap();
}

#[test]
fn a_change_answer_names_its_branch_beside_the_row() {
    let answer = serde_json::to_value(Changed::new(
        json!({ "key": "a" }),
        RunningWork::GracefulResume,
    ))
    .unwrap();
    assert_eq!(
        answer,
        json!({ "key": "a", "runningWork": "graceful-resume" })
    );
}
