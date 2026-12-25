//! What a thin tool's call came to short of its route's answer.

use std::fmt::Display;

use serde_json::{Value, json};

/// A service's client failure, as much of it as a tool tells.
pub trait ClientFault: Display {
    /// The status where the service answered, with the code and the sentence where it answered the error shape.
    fn answered(&self) -> Option<(u16, Option<(Value, &str)>)>;
}

#[cfg(feature = "client")]
impl<C> ClientFault for bmo_app_client::CallError<C>
where
    C: bmo_app_client::ServiceCode + serde::Serialize,
{
    fn answered(&self) -> Option<(u16, Option<(Value, &str)>)> {
        match self {
            Self::Answered { status, error } => {
                Some((*status, Some((json!(error.code), error.error.as_str()))))
            }
            Self::Unreadable { status, .. } => Some((*status, None)),
            Self::Transport(_) => None,
        }
    }
}

/// What a tool's call came to short of the route's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToolFailure<F> {
    /// The arguments are not the shape the tool takes.
    Arguments(String),
    /// The call reached no answer of the route's shape.
    Client(F),
}

impl<F: ClientFault> ToolFailure<F> {
    /// The failure as the tool error's content.
    pub fn content(&self) -> Value {
        match self {
            Self::Arguments(why) => json!({ "code": "bad-request", "error": why }),
            Self::Client(failure) => match failure.answered() {
                Some((status, Some((code, error)))) => {
                    json!({ "status": status, "code": code, "error": error })
                }
                Some((status, None)) => json!({ "status": status, "error": failure.to_string() }),
                None => json!({ "error": failure.to_string() }),
            },
        }
    }
}
