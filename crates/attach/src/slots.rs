//! Who fills a slot, read off the list of attachments (`docs/attach.md`, 「Slots」).

use std::time::Duration;

use tokio::sync::Mutex;
use tokio::time::Instant;

use crate::{Account, Attachment, Fault};

/// How long a read of the list is reused.
const REUSED: Duration = Duration::from_secs(60);

/// The services that fill slots. The list is read again once it is older than a minute; while the account service
/// does not answer, the last list read stands.
#[derive(Debug)]
pub struct Slots {
    account: Account,
    reused: Duration,
    kept: Mutex<Option<(Instant, Vec<Attachment>)>>,
}

impl Slots {
    pub fn new(account: Account) -> Self {
        Self {
            account,
            reused: REUSED,
            kept: Mutex::new(None),
        }
    }

    /// The same reads, each list reused for `time` instead of a minute.
    pub fn reusing(mut self, time: Duration) -> Self {
        self.reused = time;
        self
    }

    /// Every service that fills `slot`, in the order of their names; none for a slot nothing fills. An error is a
    /// list that was never read.
    pub async fn all(&self, slot: &str) -> Result<Vec<Attachment>, Fault> {
        let mut filling: Vec<Attachment> = self
            .list()
            .await?
            .into_iter()
            .filter(|one| one.fills.iter().any(|fill| fill.slot == slot))
            .collect();
        filling.sort_by(|one, other| one.service.cmp(&other.service));
        Ok(filling)
    }

    /// The first by name of the services that fill `slot`, none where nothing does.
    pub async fn first(&self, slot: &str) -> Result<Option<Attachment>, Fault> {
        Ok(self.all(slot).await?.into_iter().next())
    }

    async fn list(&self) -> Result<Vec<Attachment>, Fault> {
        let mut kept = self.kept.lock().await;
        if let Some((read, list)) = kept.as_ref()
            && read.elapsed() < self.reused
        {
            return Ok(list.clone());
        }
        match self.account.attachments().await {
            Ok(list) => {
                *kept = Some((Instant::now(), list.clone()));
                Ok(list)
            }
            Err(why) if why.may_pass() => match kept.as_mut() {
                Some((read, list)) => {
                    *read = Instant::now();
                    Ok(list.clone())
                }
                None => Err(why),
            },
            Err(why) => Err(why),
        }
    }
}
