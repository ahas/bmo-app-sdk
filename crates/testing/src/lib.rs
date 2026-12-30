//! What services' tests share, as the repository's `docs/testing.md` states it.

mod account;
mod alone;
mod platform_mode;
mod port;
#[cfg(feature = "postgres")]
pub mod postgres;
mod road;

pub use account::{Account, Check, Declaration};
pub use alone::{AloneRun, alone};
pub use platform_mode::platform_mode_step;
pub use port::HeldPort;
pub use road::call_takes_the_address;
#[cfg(unix)]
pub use road::call_takes_the_socket;
