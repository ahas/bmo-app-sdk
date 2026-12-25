//! The plumbing under a published client, as the repository's `docs/client.md` states it.

mod calls;
mod error;

pub use calls::{Calls, Retried};
pub use error::{CallError, CallResult, ServiceCode, WireError};
