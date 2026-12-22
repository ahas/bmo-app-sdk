//! The application manifest `bmo-app.toml` as every piece of the SDK reads it (docs/manifest.md): its fields, its
//! families, what each tool and input declares, the service's holder line and skills, and the branch running work
//! takes when the application is replaced. The generator renders its readings from it and the service skeleton
//! reads the same model at run time, so the two never read the manifest apart.

mod check;
mod model;
mod values;

pub use check::small_alphabet;
pub use model::*;
