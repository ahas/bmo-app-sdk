//! The layered read, and what follows from it.

use std::collections::HashMap;
use std::ffi::OsString;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use config::{Config, Environment, File, FileFormat};
use serde::de::DeserializeOwned;

/// The settings file a deployment may give.
pub const SETTINGS_FILE: &str = "settings.toml";
/// The file a deployment overrides it with.
pub const LOCAL_SETTINGS_FILE: &str = "settings.local.toml";

/// `defaults`, then the two files of `dir` where they stand, then the variables of `prefix`, read from
/// `environment` where it is given and from the process's own where it is not.
pub fn read<T: DeserializeOwned>(
    defaults: &str,
    prefix: &str,
    dir: &Path,
    environment: Option<HashMap<String, String>>,
) -> Result<T, String> {
    let environment = Environment::with_prefix(prefix)
        .prefix_separator("_")
        .separator("__")
        .try_parsing(true)
        .source(environment);
    let file = |name| {
        File::from(dir.join(name))
            .format(FileFormat::Toml)
            .required(false)
    };

    Config::builder()
        .add_source(File::from_str(defaults, FileFormat::Toml))
        .add_source(file(SETTINGS_FILE))
        .add_source(file(LOCAL_SETTINGS_FILE))
        .add_source(environment)
        .build()
        .and_then(Config::try_deserialize)
        .map_err(|why| format!("the settings could not be read: {why}"))
}

/// The settings folder: the one `variable` names, else the folder above the one holding the binary.
pub fn folder(variable: &str) -> Result<PathBuf, String> {
    if let Some(named) = std::env::var_os(variable).filter(|named| !named.is_empty()) {
        return Ok(PathBuf::from(named));
    }
    let binary = std::env::current_exe().map_err(|why| {
        format!(
            "no settings folder: {variable} is not set and the binary's own place is unknown: {why}"
        )
    })?;
    binary
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            format!(
                "no settings folder: {variable} is not set and {} has no folder above its own",
                binary.display()
            )
        })
}

/// The data root `configured` names, else the conventional one under `home`.
pub fn data_root_of(configured: &Path, home: Option<OsString>) -> Result<PathBuf, String> {
    if !configured.as_os_str().is_empty() {
        return Ok(configured.to_path_buf());
    }
    home.filter(|home| !home.is_empty())
        .map(|home| PathBuf::from(home).join(".local/share/bmo/data"))
        .ok_or_else(|| {
            "the data root is set nowhere: set [server] data_root, or HOME for the conventional one"
                .to_owned()
        })
}

/// A service's own base address, as a caller on this machine reaches it.
pub fn base_address(mut listen: SocketAddr) -> String {
    if listen.ip().is_unspecified() {
        listen.set_ip([127, 0, 0, 1].into());
    }
    format!("http://{listen}")
}
