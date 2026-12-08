//! The serving loop: every application answers on the address its unit gives it and, where the
//! platform has Unix sockets, on the machine's socket standing beside that address, and stops when
//! the terminal or the service manager asks it to, in time for its stop to look like a stop and not
//! a kill.
//!
//! Both roads are the base's `bmo-app-transport` (`docs/transport.md`), handed out here as
//! [`serving`] so an application with a serving loop of its own answers the socket beside its address
//! with the same one call it already makes.

use std::future::Future;

use axum::Router;
use tokio::net::TcpListener;

/// Serves the router on the listener, and on the machine's socket beside its port, until
/// [`shutdown_signal`] ends, finishing the answers already under way before returning.
pub async fn serve(listener: TcpListener, app: Router) -> std::io::Result<()> {
    serve_until(listener, app, shutdown_signal()).await
}

/// The same loop ended by a stop the caller hands in, for an application that closes its own
/// event streams the moment the stop begins and before the last answers leave.
pub async fn serve_until(
    listener: TcpListener,
    app: Router,
    stop: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    bmo_app_transport::serving(listener, app)
        .with_graceful_shutdown(stop)
        .await
}

/// Ends on an interrupt or on the stop signal the service manager sends.
#[cfg(unix)]
pub async fn shutdown_signal() {
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .expect("the stop signal the service manager sends (SIGTERM) could not be listened for");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = terminate.recv() => {}
    }
}

/// Ends on an interrupt, the stop a platform without signals knows.
#[cfg(not(unix))]
pub async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
