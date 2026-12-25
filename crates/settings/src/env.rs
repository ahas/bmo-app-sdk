//! The env files of a machine: one read, one written for a service's tool program.

use std::path::PathBuf;
#[cfg(unix)]
use std::{io::Write, os::unix::fs::OpenOptionsExt, os::unix::fs::PermissionsExt, path::Path};

/// What writing an env file came to, and where it stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Written {
    Written(PathBuf),
    Unchanged(PathBuf),
}

fn bare(value: &str) -> bool {
    !value.is_empty()
        && !value.chars().any(|character| {
            character.is_whitespace() || matches!(character, '"' | '\'' | '`' | '#' | '$' | '\\')
        })
}

/// The text of the env file `file` for the `(variable, value)` pairs of the address and the token, or why
/// a value cannot stand in it.
pub fn env_text(file: &str, address: (&str, &str), token: (&str, &str)) -> Result<String, String> {
    for (name, value) in [address, token] {
        if !bare(value) {
            return Err(format!(
                "{name} cannot stand bare in {file}: it is empty or holds whitespace, a quote, '#', '$' or '\\'"
            ));
        }
    }
    Ok(format!(
        "{}={}\n{}={}\n",
        address.0, address.1, token.0, token.1
    ))
}

// Writing the file rests on Unix file modes; reading one stands on every platform.
#[cfg(unix)]
/// The env file `file` written under `data_root`, readable by its owner alone, where it would change.
pub fn write_env(
    data_root: &Path,
    file: &str,
    address: (&str, &str),
    token: (&str, &str),
) -> Result<Written, String> {
    let path = data_root.join(file);
    let text = env_text(file, address, token)?;
    if std::fs::read(&path).is_ok_and(|standing| standing == text.as_bytes()) {
        return Ok(Written::Unchanged(path));
    }
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|why| format!("{}: {why}", folder.display()))?;
    }
    write_private(&path, &text).map_err(|why| format!("{}: {why}", path.display()))?;
    Ok(Written::Written(path))
}

#[cfg(unix)]
// The mode is set before the token is written, on a file that already stood too.
fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)?;
    file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    file.set_len(0)?;
    file.write_all(text.as_bytes())
}

/// Every `KEY=value` line of an env file's text, in its order.
pub fn env_file_values(text: &str) -> Vec<(String, String)> {
    // No dotenv reader: a password may hold spaces and stands unquoted, which one refuses.
    text.lines()
        .filter_map(|line| {
            let (key, value) = line.split_once('=')?;
            let key = key.trim();
            (!key.is_empty()).then(|| (key.to_owned(), value.trim().to_owned()))
        })
        .collect()
}

/// The last value the text names under `key`, where that value is not empty.
pub fn env_file_value(text: &str, key: &str) -> Option<String> {
    env_file_values(text)
        .into_iter()
        .rev()
        .find(|(name, _)| name == key)
        .map(|(_, value)| value)
        .filter(|value| !value.is_empty())
}
