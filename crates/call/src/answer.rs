//! What a call is answered with: the protocol's tool result.

use std::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One piece of an answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Content {
    Text {
        text: String,
    },
    Image {
        /// The picture, base64 encoded.
        data: String,
        #[serde(rename = "mimeType")]
        mime_type: String,
    },
}

/// A tool's answer. A refusal is an answer marked as an error, which the model reads as it reads any
/// other. A tool that declares an output schema answers the object beside its text, which is the same
/// object written out.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub content: Vec<Content>,
    #[serde(rename = "isError", default)]
    pub is_error: bool,
    #[serde(
        rename = "structuredContent",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub structured: Option<Value>,
}

impl Answer {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            content: vec![Content::Text { text: text.into() }],
            is_error: false,
            structured: None,
        }
    }

    /// What the tool would not do, said as it is: marked as an error.
    pub fn refusal(text: impl Into<String>) -> Self {
        Self {
            is_error: true,
            ..Self::text(text)
        }
    }

    /// An object as a tool with an output schema answers it: the object, and the same object as its text.
    pub fn structured(object: Value) -> Self {
        Self {
            content: vec![Content::Text {
                text: object.to_string(),
            }],
            is_error: false,
            structured: Some(object),
        }
    }

    /// A tool that could not read what it answers out of: the reason, marked as an error.
    pub fn failure(reason: impl fmt::Display) -> Self {
        Self::refusal(format!("ERROR: {reason}"))
    }

    /// The text of every text piece, joined, as a reader of text alone reads the answer.
    pub fn plain(&self) -> String {
        self.content
            .iter()
            .filter_map(|piece| match piece {
                Content::Text { text } => Some(text.as_str()),
                Content::Image { .. } => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// A call the tool never ran: what it was handed does not fit its input. The host answers it as the
/// protocol's invalid-arguments error rather than as the tool's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallError {
    InvalidArguments(String),
}

impl fmt::Display for CallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArguments(why) => write!(f, "invalid arguments: {why}"),
        }
    }
}

impl std::error::Error for CallError {}

/// The arguments of the entry `name` as its input type, or the failure saying why they do not read.
pub fn arguments<T: DeserializeOwned>(name: &str, arguments: Value) -> Result<T, Answer> {
    serde_json::from_value(arguments)
        .map_err(|why| Answer::failure(format!("invalid arguments: {name}: {why}")))
}
