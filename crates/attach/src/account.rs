//! The account service as one unit calls it for what attaches.

use std::fmt;
use std::path::Path;
use std::time::Duration;

use bmo_app_manifest::Offer;
use bmo_chain::{CALLER_KEY, Chain, Designed, identity_key};
use reqwest::{Method, RequestBuilder, Response, StatusCode, redirect};
use serde::de::DeserializeOwned;

use crate::wire::{AttachmentList, AttachmentWrite, OwnerList};
use crate::{Attachment, OwnerChange, OwnerRead, OwnerWrite};

/// How long one call has to be answered.
const WAIT: Duration = Duration::from_secs(30);
/// How long the list of changed owners has, over the minute the account service may hold it.
const FOLLOW_WAIT: Duration = Duration::from_secs(90);

/// Why a call was not taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The account service was not reached, or its answer did not read.
    Unreached(String),
    /// The account service answered with this status and what it said.
    Answered { status: u16, said: String },
}

impl Fault {
    /// Whether asking again may be answered otherwise.
    pub fn may_pass(&self) -> bool {
        matches!(
            self,
            Self::Unreached(_) | Self::Answered { status: 500.., .. }
        )
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unreached(why) => formatter.write_str(why),
            Self::Answered { status, said } => {
                write!(formatter, "the account service answered {status}: {said}")
            }
        }
    }
}

impl std::error::Error for Fault {}

/// The account service's address with the server's token and the unit's own key.
#[derive(Clone, Debug)]
pub struct Account {
    address: String,
    token: String,
    key: String,
    client: reqwest::Client,
}

impl Account {
    pub fn new(address: &str, token: &str, key: &str) -> Self {
        let address = address.trim_end_matches('/').to_owned();
        // No redirect is followed: every call carries the unit's key.
        let builder = reqwest::Client::builder().redirect(redirect::Policy::none());
        let client = bmo_app_transport::apply(builder, &address)
            .build()
            .unwrap_or_default();
        Self {
            address,
            token: token.to_owned(),
            key: key.to_owned(),
            client,
        }
    }

    /// The account service a machine names in `env/web.env` of its data root, called under the key of
    /// `namespace`; none where the machine names none.
    pub fn of_machine(data_root: &Path, namespace: &str) -> Result<Option<Self>, String> {
        let path = data_root.join("env/web.env");
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(why) => return Err(format!("{} is not read: {why}", path.display())),
        };
        // The install writes `KEY=value` lines raw and unquoted, which a dotenv reader refuses.
        let value = |name: &str| {
            text.lines()
                .filter_map(|line| line.split_once('='))
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.trim())
                .filter(|value| !value.is_empty())
        };
        let (Some(address), Some(token)) = (value("WEB_ADDRESS"), value("WEB_TOKEN")) else {
            return Ok(None);
        };
        let key = identity_key(data_root, namespace)?;
        Ok(Some(Self::new(address, token, &key)))
    }

    /// States the unit's attachment whole.
    pub async fn announce(&self, address: &str, offer: &Offer) -> Result<(), Fault> {
        let body = AttachmentWrite { address, offer };
        let request = self.request(Method::PUT, "/attachments").json(&body);
        send(request, WAIT).await.map(drop)
    }

    /// The attachment stated as soon as the account service answers: one not reached, or failing, is asked
    /// again after `pause`, and a refusal is the error.
    pub async fn announce_when_answered(
        &self,
        address: &str,
        offer: &Offer,
        pause: Duration,
    ) -> Result<(), Fault> {
        loop {
            match self.announce(address, offer).await {
                Err(why) if why.may_pass() => tokio::time::sleep(pause).await,
                answered => return answered,
            }
        }
    }

    /// Declares the unit's whole list of relations, asking again after `pause` while the account service does not
    /// answer; a refusal is the error.
    pub async fn declare_when_answered(
        &self,
        relations: &[Designed],
        pause: Duration,
    ) -> Result<(), Fault> {
        Chain::new(&self.address, &self.token, "declare", WAIT)
            .declare_when_answered(&self.key, relations, pause)
            .await
            .map_err(|why| match why {
                bmo_chain::Refused::Unreached(why) => Fault::Unreached(why),
                bmo_chain::Refused::Answered { status, said } => Fault::Answered { status, said },
            })
    }

    /// Withdraws the unit's own attachment.
    pub async fn withdraw(&self) -> Result<(), Fault> {
        send(self.request(Method::DELETE, "/attachments"), WAIT)
            .await
            .map(drop)
    }

    pub async fn attachments(&self) -> Result<Vec<Attachment>, Fault> {
        let request = self.request(Method::GET, "/attachments");
        let list: AttachmentList = read(send(request, WAIT).await?).await?;
        Ok(list.attachments)
    }

    /// States the owner record `label` whole.
    pub async fn put_owner(&self, label: &str, record: &OwnerWrite) -> Result<(), Fault> {
        let request = self
            .request(Method::PUT, &format!("/owners/{label}"))
            .json(record);
        send(request, WAIT).await.map(drop)
    }

    /// Marks the owner record `label` deleted.
    pub async fn remove_owner(&self, label: &str) -> Result<(), Fault> {
        let request = self.request(Method::DELETE, &format!("/owners/{label}"));
        send(request, WAIT).await.map(drop)
    }

    /// The record `label` with what `account` may do with it; none for a label never stated.
    pub async fn owner(&self, label: &str, account: i64) -> Result<Option<OwnerRead>, Fault> {
        let request = self
            .request(Method::GET, &format!("/owners/{label}"))
            .query(&[("account", account)]);
        match send(request, WAIT).await {
            Ok(answer) => read(answer).await.map(Some),
            Err(Fault::Answered { status, .. }) if status == StatusCode::NOT_FOUND.as_u16() => {
                Ok(None)
            }
            Err(why) => Err(why),
        }
    }

    /// The records changed after `revision`, held by the account service up to a minute while there is none.
    pub async fn owners_after(&self, revision: i64) -> Result<Vec<OwnerChange>, Fault> {
        let request = self
            .request(Method::GET, "/owners")
            .query(&[("after", revision)]);
        let list: OwnerList = read(send(request, FOLLOW_WAIT).await?).await?;
        Ok(list.owners)
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        self.client
            .request(method, format!("{}{path}", self.address))
            .bearer_auth(&self.token)
            .header(CALLER_KEY, &self.key)
    }
}

async fn send(request: RequestBuilder, wait: Duration) -> Result<Response, Fault> {
    let answer = request.timeout(wait).send().await.map_err(unreached)?;
    let status = answer.status();
    if status.is_success() {
        return Ok(answer);
    }
    Err(Fault::Answered {
        status: status.as_u16(),
        said: answer.text().await.unwrap_or_default(),
    })
}

async fn read<T: DeserializeOwned>(answer: Response) -> Result<T, Fault> {
    answer.json().await.map_err(unreached)
}

fn unreached(why: reqwest::Error) -> Fault {
    Fault::Unreached(format!("the account service was not reached: {why}"))
}
