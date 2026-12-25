//! The parts of an API document and of a tool's schema, as the repository's `docs/openapi.md` states them.

mod document;
mod plugin;
mod schema;

pub use document::{
    content, error_answer, narrowed_query, optional_query, path_parameter, path_parameter_of,
    query, with,
};
pub use plugin::{Declares, Inputs, answered};
pub use schema::{generated, generator, standing_alone};
