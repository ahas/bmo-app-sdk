//! The verb frame every noun of an application's API stands in (`docs/service.md`, 「The verb frame」): the five
//! verbs `list`, `show`, `add`, `set` and `remove` under one path, a change that is a patch, and a verb the noun
//! does not allow answered as a refusal saying so rather than left out. The noun names itself, its fields and what
//! each verb does; the frame is the routes, the shapes and the refusals.

use std::future::{Future, ready};

use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::extract::{FromRequestParts, Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Deserializer, Serialize};

use crate::answer::Refused;
use crate::branch::{Changed, RunningWork};

/// One field of a change: left out, it keeps what stands; `null`, it clears it; a value, it sets it. The field is
/// declared with `#[serde(default)]`, so a field the body leaves out reads as kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Patch<T> {
    #[default]
    Keep,
    Clear,
    Set(T),
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Patch<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match Option::<T>::deserialize(deserializer)? {
            None => Self::Clear,
            Some(value) => Self::Set(value),
        })
    }
}

impl<T> Patch<T> {
    /// Whether the change leaves the field as it stands.
    pub fn is_keep(&self) -> bool {
        matches!(self, Self::Keep)
    }

    /// The change applied to a field that may stand empty.
    pub fn apply(self, field: &mut Option<T>) {
        match self {
            Self::Keep => {}
            Self::Clear => *field = None,
            Self::Set(value) => *field = Some(value),
        }
    }

    /// The change applied to a field that always holds a value; clearing it is refused, naming the field.
    pub fn apply_required(self, field: &mut T, name: &str) -> Result<(), Refused> {
        match self {
            Self::Keep => Ok(()),
            Self::Clear => Err(Refused::bad_request(format!(
                "{name} always holds a value and is never cleared."
            ))
            .next(format!(
                "Leave {name} out to keep it, or give it a new value."
            ))),
            Self::Set(value) => {
                *field = value;
                Ok(())
            }
        }
    }
}

/// A list field's change: the members to add and the members to remove, never the list whole, so a change names
/// only what it means to move. A member added that stands already, or removed that stands nowhere, changes nothing.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ListPatch<T> {
    #[serde(default = "Vec::new")]
    pub add: Vec<T>,
    #[serde(default = "Vec::new")]
    pub remove: Vec<T>,
}

impl<T> Default for ListPatch<T> {
    fn default() -> Self {
        Self {
            add: Vec::new(),
            remove: Vec::new(),
        }
    }
}

impl<T: PartialEq> ListPatch<T> {
    /// Whether the change moves nothing.
    pub fn is_empty(&self) -> bool {
        self.add.is_empty() && self.remove.is_empty()
    }

    /// The change applied: the removed members taken out, then each added one put at the end where it is not there.
    pub fn apply(self, list: &mut Vec<T>) {
        list.retain(|member| !self.remove.contains(member));
        for member in self.add {
            if !list.contains(&member) {
                list.push(member);
            }
        }
    }
}

/// One noun of an application's API, and what each of its verbs does. A verb the noun leaves to the frame is
/// refused as nobody's to make, so every noun answers all five, and what may not be done is said, never missing.
pub trait Noun: Send + Sync + 'static {
    /// The application's state its handlers are given.
    type State: Clone + Send + Sync + 'static;
    /// Who calls, read from the request by the application's own credentials.
    type Caller: FromRequestParts<Self::State> + Send;
    /// The key a row is named by in its path, never its display name.
    type Key: DeserializeOwned + Send + 'static;
    /// What a list call may narrow by.
    type Query: DeserializeOwned + Send + 'static;
    /// A row as the verbs answer it: an object.
    type Item: Serialize + Send;
    /// A new row's fields.
    type New: DeserializeOwned + Send + 'static;
    /// A change: each field a [`Patch`], each list field a [`ListPatch`].
    type Change: DeserializeOwned + Send + 'static;
    /// What a verb fails with; every refusal of the frame's turns into it.
    type Error: IntoResponse + From<Refused> + Send;

    /// The noun in the singular, for the sentences.
    const ONE: &'static str;
    /// The noun in the plural, the path its routes stand under.
    const MANY: &'static str;
    /// What a change does to work running on the row; the answer of `set` says it.
    const RUNNING_WORK: RunningWork = RunningWork::RunToEnd;

    /// The rows the caller reads, narrowed by the query.
    fn list(
        _state: &Self::State,
        _caller: Self::Caller,
        _query: Self::Query,
    ) -> impl Future<Output = Result<Vec<Self::Item>, Self::Error>> + Send {
        ready(Err(nobody::<Self>("list").into()))
    }

    /// One row.
    fn show(
        _state: &Self::State,
        _caller: Self::Caller,
        _key: Self::Key,
    ) -> impl Future<Output = Result<Self::Item, Self::Error>> + Send {
        ready(Err(nobody::<Self>("show").into()))
    }

    /// A new row, answered as it stands once made.
    fn add(
        _state: &Self::State,
        _caller: Self::Caller,
        _new: Self::New,
    ) -> impl Future<Output = Result<Self::Item, Self::Error>> + Send {
        ready(Err(nobody::<Self>("add").into()))
    }

    /// A row changed by the fields the change names, every other left as it stands.
    fn set(
        _state: &Self::State,
        _caller: Self::Caller,
        _key: Self::Key,
        _change: Self::Change,
    ) -> impl Future<Output = Result<Self::Item, Self::Error>> + Send {
        ready(Err(nobody::<Self>("set").into()))
    }

    /// A row removed, answered as it stood; a noun whose rows are records closes or keeps the row instead.
    fn remove(
        _state: &Self::State,
        _caller: Self::Caller,
        _key: Self::Key,
    ) -> impl Future<Output = Result<Self::Item, Self::Error>> + Send {
        ready(Err(nobody::<Self>("remove").into()))
    }
}

/// The refusal of a verb a noun does not allow anyone.
pub fn nobody<N: Noun + ?Sized>(verb: &str) -> Refused {
    Refused::nobody(
        format!("Nobody may {verb} a {}.", N::ONE),
        format!(
            "Read the {} with list or show; what it holds is kept as it stands.",
            N::MANY
        ),
    )
}

/// The five verbs' routes of a noun: `GET` and `POST /<many>`, and `GET`, `PATCH` and `DELETE /<many>/{key}`.
pub fn routes<N: Noun>() -> Router<N::State> {
    Router::new()
        .route(&format!("/{}", N::MANY), get(list::<N>).post(add::<N>))
        .route(
            &format!("/{}/{{key}}", N::MANY),
            get(show::<N>).patch(set::<N>).delete(remove::<N>),
        )
}

async fn list<N: Noun>(
    State(state): State<N::State>,
    caller: N::Caller,
    query: Result<Query<N::Query>, QueryRejection>,
) -> Response {
    let Query(query) = match query {
        Ok(query) => query,
        Err(why) => return Refused::bad_request(why.body_text()).into_response(),
    };
    answered(N::list(&state, caller, query).await, StatusCode::OK)
}

async fn show<N: Noun>(
    State(state): State<N::State>,
    caller: N::Caller,
    key: Result<Path<N::Key>, PathRejection>,
) -> Response {
    let Path(key) = match key {
        Ok(key) => key,
        Err(why) => return Refused::bad_request(why.body_text()).into_response(),
    };
    answered(N::show(&state, caller, key).await, StatusCode::OK)
}

async fn add<N: Noun>(
    State(state): State<N::State>,
    caller: N::Caller,
    new: Result<Json<N::New>, JsonRejection>,
) -> Response {
    let Json(new) = match new {
        Ok(new) => new,
        Err(why) => return Refused::bad_request(why.body_text()).into_response(),
    };
    answered(N::add(&state, caller, new).await, StatusCode::CREATED)
}

async fn set<N: Noun>(
    State(state): State<N::State>,
    caller: N::Caller,
    key: Result<Path<N::Key>, PathRejection>,
    change: Result<Json<N::Change>, JsonRejection>,
) -> Response {
    let (Path(key), Json(change)) = match (key, change) {
        (Ok(key), Ok(change)) => (key, change),
        (Err(why), _) => return Refused::bad_request(why.body_text()).into_response(),
        (_, Err(why)) => return Refused::bad_request(why.body_text()).into_response(),
    };
    match N::set(&state, caller, key, change).await {
        Ok(value) => Json(Changed::new(value, N::RUNNING_WORK)).into_response(),
        Err(error) => error.into_response(),
    }
}

async fn remove<N: Noun>(
    State(state): State<N::State>,
    caller: N::Caller,
    key: Result<Path<N::Key>, PathRejection>,
) -> Response {
    let Path(key) = match key {
        Ok(key) => key,
        Err(why) => return Refused::bad_request(why.body_text()).into_response(),
    };
    answered(N::remove(&state, caller, key).await, StatusCode::OK)
}

fn answered<T: Serialize, E: IntoResponse>(result: Result<T, E>, status: StatusCode) -> Response {
    match result {
        Ok(value) => (status, Json(value)).into_response(),
        Err(error) => error.into_response(),
    }
}
