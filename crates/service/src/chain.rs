//! The delegation chain as an application asks it (`docs/service.md`, 「The delegation chain」): the base library
//! `bmo-chain` handed on, the one judgement every application makes alike, that what the chain does not allow is
//! refused, and the reach every application's rows are read and written by: whose a row is by its two owner
//! columns, the list narrowed to one's own, one's unit, or one's unit and those below it, a write allowed to the
//! row's own person and to the heads of its unit and of every unit above, and everything else refused, the
//! superadministrator's call among it.

use std::collections::HashMap;

use axum::http::StatusCode;
use serde::Deserialize;

use bmo_chain::flag;
pub use bmo_chain::{
    Answered, CALLER_KEY, Chain, Designed, Refused as DeclarationRefused, Resolution, Subject,
    Verdict, identity_key, opens_to_anyone, path_of, read_designed,
};

use crate::answer::{Refusal, Refused};

/// Whether the chain allows the flag `key` for `subject`: true only where it resolves the flag true. An undeclared
/// kind, a subject the chain does not hold, a service that is not named or does not answer, and a flag it leaves
/// unsaid with no default are each a refusal, the superadministrator's call among them.
pub async fn allows(chain: &Chain, key: &str, subject: Subject) -> bool {
    if !chain.named() {
        return false;
    }

    match chain.resolve(key, subject).await {
        Ok(Resolution::Resolved(answer)) => flag(Some(&answer), false),
        Ok(_) | Err(_) => false,
    }
}

/// Who a call acts for: a unit that holds the application's rows by the account service's word, or one signed-in
/// person by their account's id. Which a call is, the application reads off the account service's answer to its
/// key (`Acting::of_caller`), never off a credential every unit shares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acting {
    Service,
    Person(i64),
}

impl Acting {
    /// The person a call acts for, none for a unit's own.
    pub fn person(self) -> Option<i64> {
        match self {
            Self::Service => None,
            Self::Person(person) => Some(person),
        }
    }

    /// Who the call whose bearer is `key` acts for, judged by the account service: the unit the key belongs to
    /// where it holds `relation` on `object`, or, where the call names the person it acts for, that person where
    /// the unit acts for them and they hold it. None where the account service does not hold the call, a key it
    /// does not know among them; a service that does not answer is refused as unchecked, so nothing is guessed.
    pub async fn of_caller(
        chain: &Chain,
        key: &str,
        relation: &str,
        object: &str,
        person: Option<i64>,
    ) -> Result<Option<Self>, Refused> {
        if !chain.named() {
            return Err(unchecked());
        }
        let acting_for = person.map(|person| format!("user:{person}"));
        let verdict = chain
            .check_caller(key, relation, object, acting_for.as_deref())
            .await
            .map_err(|_| unchecked())?;

        Ok(match (verdict.holds, person) {
            (false, _) => None,
            (true, Some(person)) => Some(Self::Person(person)),
            (true, None) => Some(Self::Service),
        })
    }
}

/// Whose a row is, by its two owner columns: a person's where the account column is set, whatever the unit column
/// says; else the unit's where the unit column is set; else the platform's. Beside its owner, a row may name the
/// people it is designated to, as a shared machine is designated to those who use it: they reach it to read and
/// use, never to change.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Owner {
    pub account: Option<i64>,
    pub unit: Option<i64>,
    pub designated: Vec<i64>,
}

impl Owner {
    /// A row of one person's own.
    pub fn account(account: i64) -> Self {
        Self {
            account: Some(account),
            ..Self::default()
        }
    }

    /// A row an organisation unit owns.
    pub fn unit(unit: i64) -> Self {
        Self {
            unit: Some(unit),
            ..Self::default()
        }
    }

    /// A row the platform owns, which no person reaches.
    pub fn platform() -> Self {
        Self::default()
    }

    /// A row read off its two owner columns as they stand.
    pub fn columns(account: Option<i64>, unit: Option<i64>) -> Self {
        Self {
            account,
            unit,
            designated: Vec::new(),
        }
    }

    /// The same row designated to these people beside its owner.
    pub fn designating(mut self, people: impl IntoIterator<Item = i64>) -> Self {
        self.designated.extend(people);
        self
    }
}

/// The owner parameters of a list call, as the query carries them: `ownerAccount`, one's own account; `unit`, one
/// unit; `unitSubtree=true`, that unit and every unit below it. Naming none lists every row the caller reaches.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Narrowing {
    #[serde(default)]
    pub owner_account: Option<String>,
    #[serde(default)]
    pub unit: Option<String>,
    #[serde(default)]
    pub unit_subtree: Option<String>,
}

/// The rows a narrowed list keeps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Every row the caller reaches.
    All,
    /// One person's own rows.
    Account(i64),
    /// The rows of these units: one unit, or one unit and every unit below it.
    Units(Vec<i64>),
}

/// The caller's reach over one application's rows, judged on the delegation chain by the kind the application
/// guards its units' rows with, `key`: a unit's link of that kind is written by its heads, which a head of a unit
/// above writes too. Each unit is asked once per reach; nothing outlives the call it is made for.
pub struct Reach<'a> {
    chain: &'a Chain,
    key: String,
    acting: Acting,
    scope: Scope,
    writers: HashMap<i64, bool>,
}

impl<'a> Reach<'a> {
    /// The reach of a call that lists nothing, or every row it reaches.
    pub fn new(chain: &'a Chain, key: &str, acting: Acting) -> Self {
        Self {
            chain,
            key: key.to_owned(),
            acting,
            scope: Scope::All,
            writers: HashMap::new(),
        }
    }

    /// The reach of a list call narrowed by its owner parameters: a person names only their own account, and only
    /// a unit they head or that stands below one they head; the two axes never together. The units below a unit are
    /// the account service's answer to the caller; where none answers, the named unit stands alone.
    pub async fn listed(
        chain: &'a Chain,
        key: &str,
        acting: Acting,
        narrowing: &Narrowing,
    ) -> Result<Self, Refused> {
        let mut reach = Self::new(chain, key, acting);
        reach.scope = match (&narrowing.owner_account, &narrowing.unit) {
            (Some(_), Some(_)) => {
                return Err(Refused::bad_request(
                    "A list names its owner by one axis: ownerAccount, or unit with unitSubtree.",
                )
                .next("Name ownerAccount alone, or unit alone with unitSubtree=true for the units below it."));
            }
            (None, None) => Scope::All,
            (Some(account), None) => {
                let account = whole(account).ok_or_else(|| {
                    Refused::bad_request("ownerAccount: a login account's id.")
                        .next("Name ownerAccount by the account's id, a whole number.")
                })?;
                if acting.person().is_some_and(|person| person != account) {
                    return Err(Refused::forbidden(
                        "The signed-in person may name only their own account in a list.",
                    )
                    .who_may("the account's own person, and the platform")
                    .next("Name your own account, or a unit you head with unit and unitSubtree."));
                }
                Scope::Account(account)
            }
            (None, Some(unit)) => {
                let unit = whole(unit).ok_or_else(|| {
                    Refused::bad_request("unit: an organisation unit's id.")
                        .next("Name unit by the unit's id, a whole number.")
                })?;
                let below = match narrowing.unit_subtree.as_deref().map(str::trim) {
                    None => false,
                    Some("true") => true,
                    Some(_) => {
                        return Err(Refused::bad_request(
                            "unitSubtree: true, to take the unit and the units under it as well.",
                        )
                        .next("Leave unitSubtree out, or set it to true."));
                    }
                };
                if !reach.writes_unit(unit).await? {
                    return Err(Refused::forbidden(format!(
                        "The signed-in person may name the unit {unit} in a list only where they head it or a unit above."
                    ))
                    .who_may(format!("the heads of the unit {unit} and of the units above it"))
                    .next("List without unit, or name a unit you head."));
                }
                let mut units = if below {
                    subtree(chain, unit, acting.person()).await
                } else {
                    Vec::new()
                };
                if !units.contains(&unit) {
                    units.push(unit);
                }
                Scope::Units(units)
            }
        };
        Ok(reach)
    }

    /// Who the reach acts for.
    pub fn acting(&self) -> Acting {
        self.acting
    }

    /// The rows the list keeps by its parameters.
    pub fn scope(&self) -> &Scope {
        &self.scope
    }

    /// Whether the caller writes the unit's rows: a unit's call always does; a person, where the chain answers
    /// the unit's link of the reach's kind to them as one who writes it, which its heads and those of every unit
    /// above it are. Where the account service does not answer, nothing is guessed and the call is refused.
    pub async fn writes_unit(&mut self, unit: i64) -> Result<bool, Refused> {
        let Acting::Person(person) = self.acting else {
            return Ok(true);
        };
        if let Some(held) = self.writers.get(&unit) {
            return Ok(*held);
        }
        if !self.chain.named() {
            return Ok(false);
        }
        let read = self
            .chain
            .entry(&self.key, &format!("unit:{unit}"), person)
            .await
            .map_err(|_| unchecked())?;
        let writes = match read.status {
            status if (200..300).contains(&status) => {
                read.body["writable"].as_bool().unwrap_or(false)
            }
            403 | 404 => false,
            _ => return Err(unchecked()),
        };
        self.writers.insert(unit, writes);
        Ok(writes)
    }

    /// Whether the caller reads a row: the list's parameters name it, and it is the caller's own, designated to
    /// them, or filed under a unit they write. The platform's row is read by a unit's call alone, one of a unit the
    /// account service holds the rows for.
    pub async fn reads(&mut self, owner: &Owner) -> Result<bool, Refused> {
        if !self.named(owner) {
            return Ok(false);
        }
        if let Acting::Person(person) = self.acting
            && owner.designated.contains(&person)
        {
            return Ok(true);
        }
        self.owns(owner).await
    }

    /// Whether the caller changes a row: its own person, a head of its unit or of a unit above, and a unit's
    /// call; a designation never reaches a change.
    pub async fn writes(&mut self, owner: &Owner) -> Result<bool, Refused> {
        self.owns(owner).await
    }

    /// The row is changed by the caller, or the call is refused saying who may and what to do instead; `what` names
    /// the row for the sentence.
    pub async fn require_write(&mut self, owner: &Owner, what: &str) -> Result<(), Refused> {
        if self.writes(owner).await? {
            return Ok(());
        }
        Err(refused(owner, what))
    }

    /// The row is read by the caller, or refused likewise.
    pub async fn require_read(&mut self, owner: &Owner, what: &str) -> Result<(), Refused> {
        if self.reads(owner).await? {
            return Ok(());
        }
        Err(refused(owner, what))
    }

    /// The rows of a list the caller reads, in their order; `owner` reads each row's owner.
    pub async fn keep<T>(
        &mut self,
        rows: Vec<T>,
        owner: impl Fn(&T) -> Owner,
    ) -> Result<Vec<T>, Refused> {
        let mut kept = Vec::with_capacity(rows.len());
        for row in rows {
            if self.reads(&owner(&row)).await? {
                kept.push(row);
            }
        }
        Ok(kept)
    }

    // Whether the list's parameters name the row.
    fn named(&self, owner: &Owner) -> bool {
        match &self.scope {
            Scope::All => true,
            Scope::Account(account) => owner.account == Some(*account),
            Scope::Units(units) => {
                owner.account.is_none() && owner.unit.is_some_and(|unit| units.contains(&unit))
            }
        }
    }

    // Whether the row is the caller's by the two-column rule.
    async fn owns(&mut self, owner: &Owner) -> Result<bool, Refused> {
        match (self.acting, owner.account, owner.unit) {
            (Acting::Service, ..) => Ok(true),
            (Acting::Person(person), Some(account), _) => Ok(account == person),
            (Acting::Person(_), None, Some(unit)) => self.writes_unit(unit).await,
            (Acting::Person(_), None, None) => Ok(false),
        }
    }
}

/// The refusal of a row the caller does not reach, saying whose it is to change and what to do instead.
pub fn refused(owner: &Owner, what: &str) -> Refused {
    let (whose, who_may) = match (owner.account, owner.unit) {
        (Some(_), _) => (
            "it is another person's own".to_owned(),
            "the person whose own it is, and the platform".to_owned(),
        ),
        (None, Some(unit)) => (
            format!("it is filed under the unit {unit}, which they do not head"),
            format!("the heads of the unit {unit} and of the units above it"),
        ),
        (None, None) => (
            "it is the platform's own".to_owned(),
            "the platform".to_owned(),
        ),
    };
    Refused::forbidden(format!(
        "The signed-in person may not reach {what}: {whose}."
    ))
    .who_may(who_may)
    .next("Ask one of them to make the change, or act on a row of your own.")
}

/// The refusal of a check the account service did not answer: nothing is guessed.
pub fn unchecked() -> Refused {
    Refused::new(
        StatusCode::SERVICE_UNAVAILABLE,
        Refusal::new(
            "access-unchecked",
            "The account service did not answer who may reach this, so nothing was allowed.",
        )
        .next("Ask again once the account service answers."),
    )
}

/// The unit and every unit below it, as the account service's subtree answers them to the reader; empty where the
/// reader does not reach the unit or nothing answers.
pub async fn subtree(chain: &Chain, unit: i64, reader: Option<i64>) -> Vec<i64> {
    let Ok(read) = chain.read(&format!("/units/{unit}/subtree"), reader).await else {
        return Vec::new();
    };
    if !read.ok() {
        return Vec::new();
    }
    read.body["units"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|one| one["id"].as_i64())
        .collect()
}

// A query value as a whole number.
fn whole(text: &str) -> Option<i64> {
    text.trim().parse::<i64>().ok()
}
