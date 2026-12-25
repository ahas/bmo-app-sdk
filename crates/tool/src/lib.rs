//! The plumbing of a service's tool program, as the repository's `docs/tool.md` states it.

pub mod entry;
pub mod route;

/// The protocol version the host hands a call with.
pub const PROTOCOL: u32 = 1;
/// The record's variable naming the data root.
pub const DATA_ROOT_VARIABLE: &str = "BMO_DATA_DIR";
