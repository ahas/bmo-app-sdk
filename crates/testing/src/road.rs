//! The two road checks (`docs/transport.md`): the socket where one answers beside the port, the address
//! everywhere else.

use std::future::Future;

use axum::Router;
use tokio::net::TcpListener;

// A listener on a free loopback port, with its base address.
async fn loopback() -> (TcpListener, String) {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("a loopback port is free");
    let base = format!(
        "http://{}",
        listener.local_addr().expect("the port is known")
    );
    (listener, base)
}

fn every_call_said(said: &[String], road: &str) {
    assert!(!said.is_empty(), "no call was made");
    assert!(
        said.iter().all(|one| one == road),
        "every call takes the {road}: {said:?}"
    );
}

/// Stands `router("address")` on a port and `router("socket")` on the socket beside it, and fails unless each
/// call `call` makes of that base address is answered by the socket. `call` answers what each call was told.
#[cfg(unix)]
pub async fn call_takes_the_socket<F: Future<Output = Vec<String>>>(
    router: impl Fn(&'static str) -> Router,
    call: impl FnOnce(String) -> F,
) {
    let (listener, base) = loopback().await;
    let held = bmo_app_transport::beside(&listener)
        .into_iter()
        .next()
        .expect("the socket beside the port");
    let (on_socket, standing) = held.into_parts();
    let (address, socket) = (router("address"), router("socket"));
    let over_address = tokio::spawn(async move { axum::serve(listener, address).await });
    let over_socket = tokio::spawn(async move { axum::serve(on_socket, socket).await });

    every_call_said(&call(base).await, "socket");

    over_address.abort();
    over_socket.abort();
    drop(standing);
}

/// Stands `router("address")` on a port with no socket beside it, and fails unless each call `call` makes of
/// that base address is answered there.
pub async fn call_takes_the_address<F: Future<Output = Vec<String>>>(
    router: impl Fn(&'static str) -> Router,
    call: impl FnOnce(String) -> F,
) {
    let (listener, base) = loopback().await;
    // A socket an earlier process left under this port's name would be taken instead.
    #[cfg(unix)]
    if let Some(standing) = bmo_app_transport::path_for(&base) {
        let _ = std::fs::remove_file(standing);
    }
    let address = router("address");
    let over_address = tokio::spawn(async move { axum::serve(listener, address).await });

    every_call_said(&call(base).await, "address");

    over_address.abort();
}
