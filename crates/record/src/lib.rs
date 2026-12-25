//! A harness's record read, as the repository's `docs/record.md` states it.

mod json;
mod reading;

pub use json::{Json, number_text, quoted};
pub use reading::{flatten, result_state, rollout_input, rollout_item};
