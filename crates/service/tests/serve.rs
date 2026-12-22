//! The serving loop answers the router on the address it was given and on the machine's socket
//! beside it, and takes that socket away when the loop ends.

use axum::Router;
use axum::routing::get;
use bmo_app_service::{RunningWork, serve_as_until, transport};
use tokio::sync::oneshot;

fn router() -> Router {
    Router::new().route("/ping", get(|| async { "pong" }))
}

async fn said(url: &str, by_socket: bool) -> String {
    let answer = if by_socket {
        transport::client(url)
            .expect("a client for the address")
            .get(url)
            .send()
            .await
    } else {
        reqwest::get(url).await
    }
    .expect("the service answered");
    answer.text().await.expect("the answer was read")
}

#[tokio::test]
async fn one_router_is_answered_on_the_address_and_on_the_socket_beside_it() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/ping", listener.local_addr().unwrap());
    let (stop, stopped) = oneshot::channel::<()>();
    let standing = transport::path_for(&url).expect("a port of this machine's own has a socket");
    let loop_ended = tokio::spawn(serve_as_until(
        listener,
        router(),
        RunningWork::RunToEnd,
        async move {
            let _ = stopped.await;
        },
    ));

    assert_eq!(said(&url, false).await, "pong", "the address answers");
    assert!(standing.exists(), "a socket stands beside the address");
    assert_eq!(
        said(&url, true).await,
        "pong",
        "and the socket beside it answers"
    );

    stop.send(()).unwrap();
    loop_ended
        .await
        .expect("the loop was running")
        .expect("the loop ended whole");
    assert!(
        !standing.exists(),
        "the socket went with the loop that answered on it"
    );
}
