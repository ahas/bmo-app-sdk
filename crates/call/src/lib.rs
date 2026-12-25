//! One call of the tool host's protocol, as the repository's `docs/call.md` states it.

mod answer;
mod asking;
mod handed;
mod input;

pub use answer::{Answer, CallError, Content, arguments};
#[cfg(unix)]
pub use asking::ask_line;
pub use asking::{CallBack, Sockets};
pub use handed::{Asked, Handed, PROTOCOL, Unread, answer_standard_io, read_handed};
pub use input::NonEmpty;
