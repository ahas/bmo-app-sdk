//! What a call came in under (`docs/service.md`, 「The credential」).

use axum::http::{HeaderMap, header};

/// The credential a call came in under.
#[derive(Clone, PartialEq, Eq)]
pub enum Credential {
    /// The service token.
    Service,
    /// The console's credential.
    Console,
    /// Neither token: a unit's own key, which the account service answers for.
    Key(String),
}

// A key is a secret, so it is never printed.
impl std::fmt::Debug for Credential {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Service => "Service",
            Self::Console => "Console",
            Self::Key(_) => "Key(..)",
        })
    }
}

/// The text after `Bearer ` in `Authorization`, trimmed.
pub fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .map(str::trim)
}

/// A header's text, none where it is absent or blank.
pub fn header_text<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get(name)?
        .to_str()
        .ok()
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

/// What the call's bearer is; none where it carries none or an empty one, which the service answers 401.
pub fn credential(
    headers: &HeaderMap,
    service_token: &str,
    console_token: &str,
) -> Option<Credential> {
    let given = bearer(headers).filter(|given| !given.is_empty())?;
    Some(if given == service_token {
        Credential::Service
    } else if given == console_token {
        Credential::Console
    } else {
        Credential::Key(given.to_owned())
    })
}
