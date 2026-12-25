//! What services' tests share, as the repository's `docs/testing.md` states it.

mod account;
mod road;

pub use account::{Account, Check, Declaration};
pub use road::call_takes_the_address;
#[cfg(unix)]
pub use road::call_takes_the_socket;
