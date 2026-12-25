//! The client of what attaches, as the repository's `docs/attach.md` states it: a service's attachment stated and
//! withdrawn, the list of attachments read, owner records written and read, and followed by revision. It stands on no
//! service skeleton, so a service takes it alone.

mod account;
mod follow;
mod listening;
mod packs;
mod slots;
mod wire;

pub use account::{Account, Fault};
pub use bmo_app_manifest::{Fill, LinkKind, Offer, Section, SectionDefault};
pub use follow::{Follower, Pace};
pub use listening::address_of;
pub use packs::{Packs, read_packs};
pub use slots::Slots;
pub use wire::{Access, Attachment, OwnerChange, OwnerRead, OwnerWrite, Person};
