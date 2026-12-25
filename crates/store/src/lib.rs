//! A service's way to its PostgreSQL database, as the repository's `docs/store.md` states it.

mod adopt;
mod fault;
mod pool;
mod statement;

pub use adopt::{adopt, held_versions};
pub use pool::{connect, connect_lazy, plan_outlived, pool, replanned, shape_moved};
pub use sea_orm;
pub use statement::{all, one, run, statement};
