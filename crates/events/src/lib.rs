//! The window of the events a service publishes, as the repository's `docs/events.md` states it.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::response::sse::Event as Sent;
use futures_util::{Stream, StreamExt, stream};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::sync::watch;

/// How many events are kept.
pub const KEPT: usize = 1000;

/// One event the service publishes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct StreamEvent {
    pub id: i64,
    pub kind: String,
    pub at: i64,
    pub data: Value,
}

/// One event, and what the service keeps beside it to judge its readers.
#[derive(Clone, Debug)]
pub struct Record<A> {
    pub event: StreamEvent,
    pub kept: A,
}

/// The last number given and the events kept.
type Window<A> = (i64, VecDeque<Record<A>>);

/// The kept events and the live readers.
pub struct Events<A = ()> {
    window: Mutex<Window<A>>,
    first: i64,
    live: broadcast::Sender<Record<A>>,
    stop: watch::Sender<bool>,
}

impl<A: Clone + Send + 'static> Default for Events<A> {
    fn default() -> Self {
        Self::new()
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_millis() as i64)
        .unwrap_or(0)
}

impl<A: Clone + Send + 'static> Events<A> {
    pub fn new() -> Self {
        let first = now_ms() * 1000;
        let (live, _) = broadcast::channel(KEPT);
        let (stop, _) = watch::channel(false);
        Self {
            window: Mutex::new((first, VecDeque::new())),
            first,
            live,
            stop,
        }
    }

    // A lock a panic poisoned stops the call: the window may stand half written.
    fn window(&self) -> MutexGuard<'_, Window<A>> {
        self.window
            .lock()
            .expect("the kept events are unreadable: a call panicked holding them")
    }

    /// The number the first event of this run would take, less one.
    pub fn first(&self) -> i64 {
        self.first
    }

    /// One event published.
    pub fn publish(&self, kind: &str, data: Value, kept: A) {
        let mut window = self.window();
        window.0 += 1;
        let record = Record {
            event: StreamEvent {
                id: window.0,
                kind: kind.to_owned(),
                at: now_ms(),
                data,
            },
            kept,
        };
        window.1.push_back(record.clone());
        while window.1.len() > KEPT {
            window.1.pop_front();
        }
        // Sent under the lock, so the live readers take the events in their numbers' order.
        let _ = self.live.send(record);
    }

    /// The events kept after `after`, and whether `after` stands before the window (and so is gone).
    pub fn after(&self, after: i64) -> (Vec<Record<A>>, bool) {
        let window = self.window();
        let oldest = window
            .1
            .front()
            .map(|record| record.event.id)
            .unwrap_or(window.0 + 1);
        let gone = after < self.first || after + 1 < oldest;
        let kept = window
            .1
            .iter()
            .filter(|record| record.event.id > after)
            .cloned()
            .collect();
        (kept, gone)
    }

    /// The last number given.
    pub fn latest(&self) -> i64 {
        self.window().0
    }

    /// A reader of the events published from now, for what follows them beside the streams.
    pub fn subscribe(&self) -> broadcast::Receiver<Record<A>> {
        self.live.subscribe()
    }

    /// The kept events after `after` and then each one published, or those published from now where no
    /// number is named; none where `after` is gone. The stream does not end at [`Events::stop`] by
    /// itself: take it until [`Events::stopped`].
    pub fn follow(
        &self,
        after: Option<i64>,
    ) -> Option<impl Stream<Item = Record<A>> + Send + use<A>> {
        // Subscribed before the backlog is read, so nothing published between the two is missed.
        let live = self.subscribe();
        let backlog = match after {
            Some(after) => {
                let (kept, gone) = self.after(after);
                if gone {
                    return None;
                }
                kept
            }
            None => Vec::new(),
        };
        let cursor = backlog
            .last()
            .map(|record| record.event.id)
            .or(after)
            .unwrap_or_else(|| self.latest());
        let live = stream::unfold((live, cursor), |(mut live, cursor)| async move {
            loop {
                match live.recv().await {
                    Ok(record) if record.event.id > cursor => {
                        let id = record.event.id;
                        return Some((record, (live, id)));
                    }
                    Ok(_) | Err(RecvError::Lagged(_)) => continue,
                    Err(RecvError::Closed) => return None,
                }
            }
        });
        Some(stream::iter(backlog).chain(live))
    }

    /// Ends every open stream.
    pub fn stop(&self) {
        let _ = self.stop.send(true);
    }

    /// Resolves once the streams are ended.
    pub fn stopped(&self) -> impl Future<Output = ()> + Send + 'static + use<A> {
        let mut stop = self.stop.subscribe();
        async move {
            let _ = stop.wait_for(|stopped| *stopped).await;
        }
    }
}

/// The server-sent event of one event.
pub fn sent(event: &StreamEvent) -> Sent {
    Sent::default()
        .event(event.kind.clone())
        .id(event.id.to_string())
        .json_data(event)
        .unwrap_or_else(|_| Sent::default().comment("an event that did not render"))
}
