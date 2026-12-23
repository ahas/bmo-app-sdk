//! The bodies the calls carry, as `docs/attach.md` states them.

use std::collections::BTreeMap;

use bmo_app_manifest::{Fill, LinkKind, Offer, Section};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub(crate) struct AttachmentWrite<'a> {
    pub address: &'a str,
    #[serde(flatten)]
    pub offer: &'a Offer,
}

/// One attached service.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Attachment {
    pub service: String,
    pub address: String,
    pub name: BTreeMap<String, String>,
    pub icon: String,
    #[serde(default)]
    pub links: Vec<LinkKind>,
    #[serde(default)]
    pub fills: Vec<Fill>,
    #[serde(default)]
    pub section: Option<Section>,
    #[serde(default)]
    pub removal: Option<String>,
    #[serde(default)]
    pub words: BTreeMap<String, BTreeMap<String, String>>,
}

#[derive(Deserialize)]
pub(crate) struct AttachmentList {
    pub attachments: Vec<Attachment>,
}

/// What a person may do with what an owner holds, each level including the ones before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Access {
    Read,
    Edit,
    Manage,
    Owner,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Person {
    pub account: i64,
    pub access: Access,
}

/// An owner record as its unit states it, whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OwnerWrite {
    pub name: String,
    /// The owner's chat room id.
    pub room: Option<String>,
    pub archived: bool,
    pub people: Vec<Person>,
}

/// One owner record as a follower reads it: what stands, at the revision of its last change.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct OwnerChange {
    pub owner: String,
    pub name: String,
    pub room: Option<String>,
    pub archived: bool,
    pub deleted: bool,
    pub revision: i64,
}

/// One owner record beside the access of the account asked about.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct OwnerRead {
    pub owner: String,
    pub name: String,
    pub room: Option<String>,
    pub archived: bool,
    pub deleted: bool,
    pub access: Option<Access>,
    pub revision: i64,
}

#[derive(Deserialize)]
pub(crate) struct OwnerList {
    pub owners: Vec<OwnerChange>,
}
