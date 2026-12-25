//! The keepalive schedule's rule, as the repository's `docs/keepalive.md` states it.

mod clocks;
mod plan;
mod reason;
mod switches;

pub use clocks::{Clocks, Record, usable};
pub use plan::{Candidate, Group, Pass, plan};
pub use reason::first_units;
pub use switches::is_on;
