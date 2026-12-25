//! The service skeleton every BMO service binary stands on, as stated in the repository's
//! `docs/service.md`: the JSON envelope every answer of the API route tree travels in, the
//! refusal that says who may and what next, the notice with its next step, the delegation
//! chain's reach with its default refusal, the five-verb frame with its patch, the branch
//! running work takes, the attachment stated as it serves, the serving loop that stops by it and answers the machine's socket beside
//! the address, the health verb's checks and the reading of a call's credential.
//!
//! What an application's own domain answers with is the application's; this crate answers
//! with the shape every application's answers share.

mod announce;
mod answer;
mod branch;
mod chain;
mod credential;
pub mod crud;
mod health;
mod serve;

pub use announce::announce;
pub use answer::{Notice, Refusal, Refused, answer, not_found, refusal};
pub use bmo_app_attach as attach;
pub use bmo_app_manifest::{self as manifest, Manifest};
pub use bmo_app_transport as transport;
pub use branch::{Changed, RunningWork, serve_as, serve_as_until};
pub use chain::{
    Acting, Answered, CALLER_KEY, Chain, DeclarationRefused, Designed, Narrowing, Owner, Reach,
    Resolution, Scope, Subject, Verdict, allows, identity_key, opens_to_anyone, path_of,
    read_designed, refused, subtree, unchecked,
};
pub use credential::{Credential, bearer, credential, header_text};
pub use crud::{ListPatch, Noun, Patch, routes};
pub use health::{check as health_check, check_site as site_check};
pub use serve::shutdown_signal;

/// The error every skeleton part hands back: any boxed error a thread can carry.
pub type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// The application's own manifest, read from the `bmo-app.toml` at the root of the crate that names it, as the
/// generator read it: what the skeleton's devices take from it, the branch running work takes above all.
#[macro_export]
macro_rules! manifest {
    () => {
        $crate::Manifest::parse(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/bmo-app.toml"
        )))
    };
}
