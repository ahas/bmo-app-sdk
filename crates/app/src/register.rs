//! The machine's checkout register and the applications standing in it (docs/app-command.md):
//! the file `BMO_TESTBED_CHECKOUTS` names, else the data root's `testbed/checkouts.toml`. The
//! testbed's own document states the format; this reads what the applications stand in: a
//! `checkouts` list whose entries are paths, each a string or a table naming its `path`.

use std::path::{Path, PathBuf};

use bmo_app_manifest::MANIFEST;

/// One application this machine carries.
pub struct Application {
    /// The name its manifest gives it.
    pub name: String,
    /// The checkout the manifest names where it names one; the register's line otherwise.
    pub checkout: PathBuf,
    /// Where its manifest stands.
    pub manifest: PathBuf,
}

/// What a manifest standing in a registered checkout answers.
pub enum Found {
    /// A manifest stands there and reads.
    Application(Application),
    /// A manifest stands there and does not read.
    Unread { checkout: PathBuf, reason: String },
}

/// Why a named application was not found.
pub enum Search {
    /// No application of that name stands among the register's checkouts.
    NotFound,
    /// The register does not read: the reason.
    Refused(String),
}

/// Where the register stands, or why no place for it is named.
fn path() -> Result<PathBuf, String> {
    if let Some(named) = std::env::var_os("BMO_TESTBED_CHECKOUTS") {
        return Ok(PathBuf::from(named));
    }
    Ok(data_root()?.join("testbed").join("checkouts.toml"))
}

/// Reads the register: every checkout it names, resolved to where each stands, in the order named, or why
/// it does not read, worded for a person. A register that stands nowhere holds no checkouts.
pub fn read() -> Result<Vec<PathBuf>, String> {
    let file = path()?;
    let text = match std::fs::read_to_string(&file) {
        Ok(text) => text,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(why) => return Err(format!("cannot read {}: {why}", file.display())),
    };
    let document: toml::Table = text
        .parse()
        .map_err(|why| format!("{}: {why}", file.display()))?;
    let entries = match document.get("checkouts") {
        Some(toml::Value::Array(entries)) => entries,
        Some(_) => return Err(format!("{}: `checkouts` is not a list", file.display())),
        None => return Err(format!("{}: no `checkouts` list stands", file.display())),
    };
    let mut resolved = Vec::new();
    for (place, entry) in entries.iter().enumerate() {
        let given = match entry {
            toml::Value::String(given) => Some(given.as_str()),
            toml::Value::Table(fields) => fields.get("path").and_then(toml::Value::as_str),
            _ => None,
        };
        let Some(given) = given else {
            return Err(format!(
                "{}: checkout {} names no path",
                file.display(),
                place + 1
            ));
        };
        let checkout =
            resolve(given, &file).map_err(|reason| format!("{}: {reason}", file.display()))?;
        resolved.push(checkout);
    }
    Ok(resolved)
}

/// What the checkout at `checkout` answers about the application it carries: none where no manifest
/// stands there.
pub fn application(checkout: &Path) -> Option<Found> {
    let manifest = checkout.join(MANIFEST);
    if !manifest.is_file() {
        return None;
    }
    let unread = |reason| Found::Unread {
        checkout: checkout.to_path_buf(),
        reason,
    };
    let declared = match bmo_app_declare::read_manifest(&manifest) {
        Ok(declared) => declared,
        Err(reason) => return Some(unread(reason)),
    };
    let named = match declared.checkout.as_deref().map(expand).transpose() {
        Ok(named) => named,
        Err(reason) => return Some(unread(format!("{}: {reason}", manifest.display()))),
    };
    Some(Found::Application(Application {
        name: declared.name,
        checkout: named.unwrap_or_else(|| checkout.to_path_buf()),
        manifest,
    }))
}

/// Every application, and every manifest that does not read, among the register's checkouts,
/// in register order; the reason the register does not read where it does not.
pub fn carried() -> Result<Vec<Found>, String> {
    Ok(read()?
        .iter()
        .filter_map(|checkout| application(checkout))
        .collect())
}

/// The application named `wanted`, among the register's checkouts.
pub fn lookup(wanted: &str) -> Result<Application, Search> {
    read()
        .map_err(Search::Refused)?
        .iter()
        .find_map(|checkout| match application(checkout) {
            Some(Found::Application(found)) if found.name == wanted => Some(found),
            _ => None,
        })
        .ok_or(Search::NotFound)
}

// A path the register names: `~/` reads under the home, an absolute path stands as given,
// and anything else beside the register file.
fn resolve(given: &str, register: &Path) -> Result<PathBuf, String> {
    let path = expand(given)?;
    Ok(match register.parent() {
        // Joining an absolute path answers that path.
        Some(folder) => folder.join(path),
        None => path,
    })
}

/// A path a manifest or the register names: `~/` reads under the home, and refuses where `HOME` is not set;
/// anything else stands as written.
fn expand(given: &str) -> Result<PathBuf, String> {
    match given.strip_prefix("~/") {
        Some(rest) => Ok(home()?.join(rest)),
        None => Ok(PathBuf::from(given)),
    }
}

// Where the machine's data root stands: `BMO_DATA_DIR`, else its default under the home, as the
// testbed's boundary document declares it. With neither variable set, no data root is named.
fn data_root() -> Result<PathBuf, String> {
    if let Some(root) = std::env::var_os("BMO_DATA_DIR").filter(|root| !root.is_empty()) {
        return Ok(PathBuf::from(root));
    }
    match home() {
        Ok(home) => Ok(home.join(".local/share/bmo/data")),
        Err(_) => Err(
            "no checkout register is named: set BMO_TESTBED_CHECKOUTS, BMO_DATA_DIR or HOME".into(),
        ),
    }
}

fn home() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .filter(|given| !given.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| "HOME is not set, so `~/` resolves to no folder".to_string())
}
