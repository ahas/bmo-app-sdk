//! Following the owner records by revision.

use std::future::Future;
use std::time::Duration;

use tokio::time::Instant;

use crate::{Account, OwnerChange};

/// What a service that follows owner records supplies: the revision it has applied, kept in its own store, and what
/// applying a record does there.
pub trait Follower: Sync {
    /// The last revision applied, zero before the first.
    fn after(&self) -> impl Future<Output = Result<i64, String>> + Send;

    /// Applies what stands in `record`; applying it twice changes nothing.
    fn apply(&self, record: &OwnerChange) -> impl Future<Output = Result<(), String>> + Send;

    /// Keeps `revision` as the last applied.
    fn keep(&self, revision: i64) -> impl Future<Output = Result<(), String>> + Send;
}

/// The pauses of a follow: after a failure `first`, doubling to `most`; an answer that came back empty at once is
/// asked again no sooner than `idle`.
#[derive(Clone, Copy, Debug)]
pub struct Pace {
    pub first: Duration,
    pub most: Duration,
    pub idle: Duration,
}

impl Default for Pace {
    fn default() -> Self {
        Self {
            first: Duration::from_secs(5),
            most: Duration::from_secs(600),
            idle: Duration::from_secs(1),
        }
    }
}

impl Account {
    /// Follows the owner records for as long as it is polled. A record that fails to apply stops the follow at the
    /// revision before it until it applies, and each reason is said once in the journal.
    pub async fn follow(&self, follower: &impl Follower, pace: Pace) {
        let mut pause = pace.first;
        let mut said = String::new();
        loop {
            let asked = Instant::now();
            match self.step(follower).await {
                Ok(applied) => {
                    pause = pace.first;
                    said.clear();
                    if applied == 0 && asked.elapsed() < pace.idle {
                        tokio::time::sleep(pace.idle).await;
                    }
                }
                Err(why) => {
                    if why != said {
                        eprintln!("the owner records are not followed: {why}");
                        said = why;
                    }
                    tokio::time::sleep(pause).await;
                    pause = (pause * 2).min(pace.most);
                }
            }
        }
    }

    async fn step(&self, follower: &impl Follower) -> Result<usize, String> {
        let after = follower.after().await?;
        let records = self
            .owners_after(after)
            .await
            .map_err(|why| why.to_string())?;
        for record in &records {
            follower
                .apply(record)
                .await
                .map_err(|why| format!("{} does not apply: {why}", record.owner))?;
            follower.keep(record.revision).await?;
        }
        Ok(records.len())
    }
}
