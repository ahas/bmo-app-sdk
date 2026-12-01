//! The roads a router is answered on: the address a unit bound, and the machine's Unix socket
//! standing beside it. The socket is stood once, here; one that cannot stand is said and leaves the
//! unit answering the address it was given, because a socket is never a reason a service does not
//! stand (`docs/transport.md`).

use std::fmt::Debug;
use std::future::{Future, IntoFuture};
use std::path::Path;
use std::pin::Pin;
use std::time::Duration;

use axum::Router;
use axum::serve::Listener;
use tokio::net::{TcpListener, UnixListener};
use tokio::sync::watch;

use crate::stand::Standing;

type Ending = Pin<Box<dyn Future<Output = ()> + Send>>;
type Road = Pin<Box<dyn Future<Output = std::io::Result<()>> + Send>>;

/// The roads a router is answered on: the address the listener bound, and the machine's socket beside
/// that address where one could stand.
#[must_use]
pub fn serving(listener: TcpListener, app: Router) -> Serving {
    let roads = crate::beside(&listener)
        .into_iter()
        .map(|socket| socket.into_parts())
        .collect();
    Serving {
        app,
        listener,
        roads,
        stop: None,
        grace: None,
    }
}

/// Every road a router is answered on, ended together by one stop. Holding it to its end, or letting
/// it go, is what keeps the socket paths: each road's path is taken away when that road ends.
pub struct Serving {
    app: Router,
    listener: TcpListener,
    roads: Vec<(UnixListener, Standing)>,
    stop: Option<Ending>,
    grace: Option<Duration>,
}

impl Serving {
    /// Ends every road once this stop ends and the answers under way have finished.
    #[must_use]
    pub fn with_graceful_shutdown(
        mut self,
        stop: impl Future<Output = ()> + Send + 'static,
    ) -> Self {
        self.stop = Some(Box::pin(stop));
        self
    }

    /// Ends a road still answering once `span` has passed since the stop began, for the work that
    /// resumes where the next run takes it up. Without it a road waits for every answer under way
    /// however long it takes.
    #[must_use]
    pub fn with_stop_grace(mut self, span: Duration) -> Self {
        self.grace = Some(span);
        self
    }

    /// Where the sockets the router is answered on stand, beside the address.
    #[must_use]
    pub fn socket_paths(&self) -> Vec<&Path> {
        self.roads
            .iter()
            .map(|(_, standing)| standing.path())
            .collect()
    }
}

impl IntoFuture for Serving {
    type Output = std::io::Result<()>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(on_every_road(self))
    }
}

/// Answers the router on every road and ends them all on one stop.
async fn on_every_road(serving: Serving) -> std::io::Result<()> {
    let Serving {
        app,
        listener,
        roads,
        stop,
        grace,
    } = serving;
    let (stopping, stopped) = watch::channel(false);
    let mut running = Vec::new();
    running.push(tokio::spawn(on(
        listener,
        app.clone(),
        stopped.clone(),
        grace,
    )));
    for (listener, standing) in roads {
        let stopped = stopped.clone();
        let app = app.clone();
        running.push(tokio::spawn(async move {
            let ended = on(listener, app, stopped, grace).await;
            // The standing is given up here, once the road it stands for has ended, and takes the
            // path with it.
            drop(standing);
            ended
        }));
    }
    // The stop's own sender is held to the end of this loop: a road ends its answers when a stop is
    // sent to it, never because nobody was left to send one.
    let waiting = stop.map(|stop| {
        let stopping = stopping.clone();
        tokio::spawn(async move {
            stop.await;
            let _ = stopping.send(true);
        })
    });
    let mut failed: Option<std::io::Error> = None;
    for road in running {
        failed = match road.await {
            Ok(Ok(())) => failed,
            Ok(Err(why)) => failed.or(Some(why)),
            Err(ended) => failed.or(Some(std::io::Error::other(format!(
                "a road ended without answering: {ended}"
            )))),
        };
    }
    if let Some(waiting) = waiting {
        waiting.abort();
    }
    match failed {
        Some(why) => Err(why),
        None => Ok(()),
    }
}

/// Answers the router on one road until the stop begins, then keeps the answers under way to their
/// end, or to the bound the running work's branch sets on them.
async fn on<L>(
    listener: L,
    app: Router,
    stopped: watch::Receiver<bool>,
    grace: Option<Duration>,
) -> std::io::Result<()>
where
    L: Listener,
    L::Addr: Debug,
{
    let mut ending = stopped.clone();
    let mut serving: Road = Box::pin(async move {
        axum::serve(listener, app)
            .with_graceful_shutdown(async move {
                let mut ended = stopped;
                let _ = ended.wait_for(|ending| *ending).await;
            })
            .await
    });
    let Some(span) = grace else {
        return (&mut serving).await;
    };
    tokio::select! {
        ended = &mut serving => ended,
        () = waited(&mut ending) => match tokio::time::timeout(span, &mut serving).await {
            Ok(ended) => ended,
            Err(_gone) => Ok(()),
        },
    }
}

/// Ends once the stop has begun, on the road's own turn at the watch.
async fn waited(stopped: &mut watch::Receiver<bool>) {
    let _ = stopped.wait_for(|ending| *ending).await;
}
