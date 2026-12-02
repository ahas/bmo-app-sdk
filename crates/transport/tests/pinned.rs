//! The machine's own switch back to TCP. This file holds one test alone, because it sets a setting of
//! the whole process that every other test of these files would read as it stands. The switch is
//! asked of a socket road, so the file stands only where the platform has one.
#![cfg(unix)]

use axum::routing::get;
use bmo_app_transport::{beside, client, path_for};

#[tokio::test]
async fn a_process_pinned_to_tcp_answers_no_socket_and_takes_none() {
    // SAFETY: this binary's one test, so nothing else in this process reads the setting as it moves.
    unsafe { std::env::set_var("BMO_TRANSPORT", "tcp") };
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let host = listener.local_addr().unwrap().to_string();
    let url = format!("http://{host}/road");

    assert!(
        beside(&listener).is_empty(),
        "a pinned process stands no socket"
    );
    assert!(path_for(&url).is_none(), "and sees none beside any address");

    let road = axum::Router::new().route("/road", get(|| async { "tcp" }));
    let over_tcp = tokio::spawn(async move { axum::serve(listener, road).await });

    let said = client(&url)
        .expect("a client for the address")
        .get(&url)
        .send()
        .await
        .expect("the unit answered")
        .text()
        .await
        .expect("the answer was read");

    assert_eq!(
        said, "tcp",
        "the call went by the address, as it did before the socket"
    );
    over_tcp.abort();
}
