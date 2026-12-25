//! What an earlier release wrote that this one no longer reads.

use std::path::{Path, PathBuf};

use toml_edit::{DocumentMut, TableLike};

/// Takes the address and token lines of `prefix` out of the web console's environment under the machine's
/// data root; true where the file was written.
pub fn retire_console_lines(prefix: &str) -> Result<bool, String> {
    let named = |name: &str| {
        std::env::var_os(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    let Some(data_root) = named("BMO_DATA_DIR")
        .or_else(|| named("HOME").map(|home| home.join(".local/share/bmo/data")))
    else {
        return Err("neither BMO_DATA_DIR nor HOME is set".to_owned());
    };
    retire_console_lines_in(&data_root, prefix)
}

/// [`retire_console_lines`] under `data_root`.
pub fn retire_console_lines_in(data_root: &Path, prefix: &str) -> Result<bool, String> {
    let link = data_root.join("env/web-console.env");
    let file = match std::fs::canonicalize(&link) {
        Ok(file) => file,
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(why) => return Err(format!("{} cannot be found: {why}", link.display())),
    };
    let text = std::fs::read_to_string(&file)
        .map_err(|why| format!("{} cannot be read: {why}", file.display()))?;
    let retired = [format!("{prefix}_ADDRESS="), format!("{prefix}_TOKEN=")];
    let kept: String = text
        .split_inclusive('\n')
        .filter(|line| !retired.iter().any(|start| line.starts_with(start)))
        .collect();
    if kept == text {
        return Ok(false);
    }
    // Written beside it with its mode and put in its place, so the file is never read half written.
    let writing = file.with_extension(format!("env.{}-writing", prefix.to_lowercase()));
    std::fs::copy(&file, &writing)
        .and_then(|_| std::fs::write(&writing, kept))
        .and_then(|()| std::fs::rename(&writing, &file))
        .map_err(|why| format!("{} cannot be written: {why}", file.display()))?;
    Ok(true)
}

// Whether the key stood under the table and was taken out.
fn taken(table: &mut dyn TableLike, key: &str) -> bool {
    match key.split_once('.') {
        Some((head, rest)) => table
            .get_mut(head)
            .and_then(|item| item.as_table_like_mut())
            .is_some_and(|inner| taken(inner, rest)),
        None => table.remove(key).is_some(),
    }
}

/// Takes `keys`, each a table's name or a `table.key`, out of the settings file and answers those that stood.
/// The file as it was is kept beside it, for the release before this one. A file that does not stand holds none.
pub fn drop_settings<'a>(file: &Path, keys: &'a [String]) -> Result<Vec<&'a str>, String> {
    let failed = |why: String| format!("{}: {why}", file.display());
    if !file.exists() {
        return Ok(Vec::new());
    }
    // The file a link names is the one written, so the link stands.
    let target = file.canonicalize().map_err(|why| failed(why.to_string()))?;
    let text = std::fs::read_to_string(&target).map_err(|why| failed(why.to_string()))?;
    let mut held: DocumentMut = text
        .parse()
        .map_err(|why: toml_edit::TomlError| failed(why.to_string()))?;
    let dropped: Vec<&str> = keys
        .iter()
        .map(String::as_str)
        .filter(|key| taken(held.as_table_mut(), key))
        .collect();
    if dropped.is_empty() {
        return Ok(dropped);
    }
    // Each copy first, so both files keep the mode the settings stood in.
    let kept = target.with_extension("toml.before-drop");
    let writing = target.with_extension("writing");
    std::fs::copy(&target, kept).map_err(|why| failed(why.to_string()))?;
    std::fs::copy(&target, &writing).map_err(|why| failed(why.to_string()))?;
    std::fs::write(&writing, held.to_string()).map_err(|why| failed(why.to_string()))?;
    std::fs::rename(&writing, &target).map_err(|why| failed(why.to_string()))?;
    Ok(dropped)
}
