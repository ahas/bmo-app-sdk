//! Which road a call takes: the socket beside the port within one machine, TCP everywhere else, and
//! the same answer down either of them. Each test stands a socket to see which road a call took, so
//! the file stands only where the platform has one.
#![cfg(unix)]

use axum::extract::Request;
use axum::routing::get;
use bmo_app_transport::{beside, client, path_for};

/// A router that says which road answered the call and what the call's own address looked like from
/// the unit answered.
fn road(said: &'static str) -> axum::Router {
    axum::Router::new().route(
        "/road",
        get(move |call: Request| async move {
            let address = call
                .headers()
                .get("host")
                .and_then(|host| host.to_str().ok())
                .unwrap_or("no host")
                .to_owned();
            format!("{said} at {address}")
        }),
    )
}

/// An address of this machine's own, held by a bound listener, and the call's URL to it.
async fn own_address() -> (tokio::net::TcpListener, String, String) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let host = listener.local_addr().unwrap().to_string();
    (listener, format!("http://{host}/road"), host)
}

async fn answered_by(url: &str) -> String {
    client(url)
        .expect("a client for the address")
        .get(url)
        .send()
        .await
        .expect("the unit answered")
        .text()
        .await
        .expect("the answer was read")
}

#[tokio::test]
async fn a_call_within_the_machine_goes_by_the_socket_and_arrives_as_it_went() {
    let (address, url, host) = own_address().await;
    let sockets = beside(&address);
    let held = sockets
        .into_iter()
        .next()
        .expect("the socket beside the port");
    // The road is answered by the listener, the path kept by its standing: the test serves on the
    // one and clears the other when its own assertions have run.
    let (on_socket, standing) = held.into_parts();
    let over_tcp = tokio::spawn(async move { axum::serve(address, road("tcp")).await });
    let over_socket = tokio::spawn(async move { axum::serve(on_socket, road("socket")).await });

    let said = answered_by(&url).await;

    assert_eq!(
        said,
        format!("socket at {host}"),
        "the socket took the call, and the unit was asked for the same address as ever"
    );
    over_tcp.abort();
    over_socket.abort();
    drop(standing);
}

#[tokio::test]
async fn a_call_with_no_socket_beside_the_port_goes_by_tcp() {
    let (address, url, host) = own_address().await;
    if let Some(standing) = path_for(&url) {
        let _ = std::fs::remove_file(standing);
    }
    let over_tcp = tokio::spawn(async move { axum::serve(address, road("tcp")).await });

    let said = answered_by(&url).await;

    assert_eq!(
        said,
        format!("tcp at {host}"),
        "with no socket beside the port the address is the road"
    );
    over_tcp.abort();
}
