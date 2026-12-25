//! The error shape, and why a call did not come back with its route's answer.

use std::fmt;

use schemars::JsonSchema;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// A service's error code type, naming the service it is of.
pub trait ServiceCode: fmt::Display + DeserializeOwned {
    /// The service as a sentence names it, such as `the sample service`.
    const SERVICE: &'static str;
}

/// The body of every answer that is not the route's own: its code and an English sentence.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[schemars(rename = "Error")]
pub struct WireError<C> {
    pub code: C,
    pub error: String,
}

impl<C> WireError<C> {
    pub fn new(code: C, error: impl Into<String>) -> Self {
        Self {
            code,
            error: error.into(),
        }
    }
}

impl<C: fmt::Display> fmt::Display for WireError<C> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{} ({})", self.error, self.code)
    }
}

/// Why a call did not come back with its route's answer.
#[derive(Debug)]
pub enum CallError<C> {
    /// The service answered in the error shape.
    Answered { status: u16, error: WireError<C> },
    /// The service answered something that is neither the route's answer nor the error shape.
    Unreadable { status: u16, body: String },
    /// The request did not reach the service, or its answer did not arrive whole.
    Transport(reqwest::Error),
}

pub type CallResult<T, C> = Result<T, CallError<C>>;

impl<C: ServiceCode> CallError<C> {
    /// A status other than success, with the body it came with: the error shape, or what was said instead.
    pub fn not_answered(status: u16, body: String) -> Self {
        match serde_json::from_str::<WireError<C>>(&body) {
            Ok(error) => Self::Answered { status, error },
            Err(_) => Self::Unreadable { status, body },
        }
    }
}

impl<C> CallError<C> {
    /// The error the service answered, where it answered one.
    pub fn wire(&self) -> Option<&WireError<C>> {
        match self {
            Self::Answered { error, .. } => Some(error),
            _ => None,
        }
    }
}

impl<C: ServiceCode> fmt::Display for CallError<C> {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let service = C::SERVICE;
        match self {
            Self::Answered { status, error } => {
                write!(out, "{service} answered {status}: {error}")
            }
            Self::Unreadable { status, body } => {
                write!(out, "{service} answered {status} unreadably: {body}")
            }
            Self::Transport(why) => write!(out, "{service} could not be asked: {why}"),
        }
    }
}

impl<C: ServiceCode + fmt::Debug> std::error::Error for CallError<C> {}

impl<C> From<reqwest::Error> for CallError<C> {
    fn from(why: reqwest::Error) -> Self {
        Self::Transport(why)
    }
}
