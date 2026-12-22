//! The three branches running work takes when a change meets it (`docs/service.md`, 「Running work」): the one
//! the application's manifest declares for its own replacement, kept by the serving loop as the service stops, and
//! the one a change verb's answer names beside what it changed.

use std::future::Future;
use std::time::Duration;

use axum::Router;
use serde::Serialize;
use tokio::net::TcpListener;

pub use bmo_app_manifest::RunningWork;

/// How long a service whose running work resumes keeps answering what it holds once its stop begins, under the
/// bound its unit gives the stop, before it ends at the checkpoint its next start takes up.
const RESUME_GRACE: Duration = Duration::from_secs(25);

/// A change's answer: the row as it stands now, and the branch the change took with the work running on it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Changed<T> {
    #[serde(flatten)]
    pub value: T,
    pub running_work: RunningWork,
}

impl<T> Changed<T> {
    pub fn new(value: T, running_work: RunningWork) -> Self {
        Self {
            value,
            running_work,
        }
    }
}

/// Serves the router on the listener, and on the machine's socket beside its port, until the stop
/// the service manager or the terminal sends, then ends what it holds by the branch the manifest
/// declares: run to the end waits for every answer under way however long it takes; graceful resume
/// waits up to 25 seconds and then ends; stop ends at once.
pub async fn serve_as(
    listener: TcpListener,
    app: Router,
    running_work: RunningWork,
) -> std::io::Result<()> {
    serve_as_until(listener, app, running_work, crate::serve::shutdown_signal()).await
}

/// The same loop ended by a stop the caller hands in.
pub async fn serve_as_until(
    listener: TcpListener,
    app: Router,
    running_work: RunningWork,
    stop: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    let announcing = crate::announce::start(&listener);
    let serving = bmo_app_transport::serving(listener, app).with_graceful_shutdown(stop);
    let served = match running_work {
        RunningWork::RunToEnd => serving.await,
        RunningWork::GracefulResume => serving.with_stop_grace(RESUME_GRACE).await,
        RunningWork::Stop => serving.with_stop_grace(Duration::ZERO).await,
    };
    if let Some(announcing) = announcing {
        announcing.abort();
    }
    served
}
