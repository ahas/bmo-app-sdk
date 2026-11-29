//! The JSON envelope every failed answer of an application's API carries, and the helpers
//! that put a route handler's result into it.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;

use crate::BoxError;

/// The body of every failed answer: one `error` string.
#[derive(Serialize)]
pub struct Problem {
    pub error: String,
}

/// A failure answered as a [`Problem`] with the given status.
pub fn problem(status: StatusCode, error: impl std::fmt::Display) -> Response {
    (
        status,
        Json(Problem {
            error: error.to_string(),
        }),
    )
        .into_response()
}

/// The 404 every router's fallback answers, in JSON like every other answer.
pub fn not_found() -> Response {
    problem(StatusCode::NOT_FOUND, "not found")
}

/// The body of a failed answer whose consumers read a code with the message.
#[derive(Serialize)]
pub struct CodeProblem {
    pub code: String,
    pub error: String,
}

/// A failure answered with the status its code carries, as `code` and `error` in one body.
///
/// A console application's console, tool and client read a code with every failure, so its
/// handlers answer through this; a plain failure that names no code keeps [`problem`].
pub fn code_problem(
    status: StatusCode,
    code: impl Into<String>,
    error: impl std::fmt::Display,
) -> Response {
    (
        status,
        Json(CodeProblem {
            code: code.into(),
            error: error.to_string(),
        }),
    )
        .into_response()
}

/// The body of a refusal of what the caller may not do: its code and sentence, who may do it, and the step the
/// caller takes next, so a refusal is never a dead end.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Refusal {
    pub code: String,
    pub error: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub who_may: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

/// A refusal answered with its status: what was refused and why, who may do it, and what to do next.
pub fn refusal(status: StatusCode, refused: Refusal) -> Response {
    (status, Json(refused)).into_response()
}

impl Refusal {
    /// A refusal of `code` saying what was refused and why.
    pub fn new(code: impl Into<String>, error: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            error: error.into(),
            who_may: None,
            next: None,
        }
    }

    /// Who may do what was refused.
    pub fn who_may(mut self, who: impl Into<String>) -> Self {
        self.who_may = Some(who.into());
        self
    }

    /// The step the caller takes instead.
    pub fn next(mut self, next: impl Into<String>) -> Self {
        self.next = Some(next.into());
        self
    }
}

/// A refusal with the status it is answered with: what a handler returns where the caller may not do what it
/// asked, and what every device of the skeleton refuses with.
#[derive(Debug)]
pub struct Refused {
    pub status: StatusCode,
    pub refusal: Refusal,
}

impl Refused {
    /// A refusal answered with `status`.
    pub fn new(status: StatusCode, refusal: Refusal) -> Self {
        Self { status, refusal }
    }

    /// The caller may not do this: `403` `forbidden`.
    pub fn forbidden(error: impl Into<String>) -> Self {
        Self::new(StatusCode::FORBIDDEN, Refusal::new("forbidden", error))
    }

    /// Nobody may do this to the noun, whoever asks: `403` `nobody-may`, the step the caller takes instead named.
    pub fn nobody(error: impl Into<String>, next: impl Into<String>) -> Self {
        Self::new(
            StatusCode::FORBIDDEN,
            Refusal::new("nobody-may", error)
                .who_may("nobody")
                .next(next),
        )
    }

    /// A body or a query that is not the shape the route takes: `400` `bad-request`.
    pub fn bad_request(error: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, Refusal::new("bad-request", error))
    }

    /// Who may do what was refused.
    pub fn who_may(mut self, who: impl Into<String>) -> Self {
        self.refusal = self.refusal.who_may(who);
        self
    }

    /// The step the caller takes instead.
    pub fn next(mut self, next: impl Into<String>) -> Self {
        self.refusal = self.refusal.next(next);
        self
    }
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.refusal.error)
    }
}

impl std::error::Error for Refused {}

impl IntoResponse for Refused {
    fn into_response(self) -> Response {
        refusal(self.status, self.refusal)
    }
}

/// A notice an application raises for a person or an agent: the fact of what changed, the step it calls for, and
/// why, where the fact alone does not say. An application hands its words to whatever carries the notice.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Notice {
    pub fact: String,
    pub next: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

impl Notice {
    /// The notice as one text: the fact, the reason under it where there is one, then the next step.
    pub fn text(&self) -> String {
        match &self.why {
            Some(why) => format!("{}\n{}\nNext: {}", self.fact, why, self.next),
            None => format!("{}\nNext: {}", self.fact, self.next),
        }
    }
}

/// A success as its JSON, a failure as a 500 [`Problem`] naming what went wrong.
pub fn answer<T: Serialize>(result: Result<T, BoxError>) -> Response {
    match result {
        Ok(value) => Json(value).into_response(),
        Err(error) => problem(StatusCode::INTERNAL_SERVER_ERROR, error),
    }
}
