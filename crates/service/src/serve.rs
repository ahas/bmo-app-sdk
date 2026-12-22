//! The stop a serving loop ends on: the one the terminal or the service manager sends, in time for a
//! service's stop to look like a stop and not a kill.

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
