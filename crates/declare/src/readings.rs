//! The readings on disk: read a manifest, check the files beside it stand as it renders them, or write them.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::*;

/// Whether an application's readings stand as its manifest has them; nothing is written.
#[derive(Debug, PartialEq, Eq)]
pub enum Check {
    /// Every reading stands where the manifest has it.
    InStep,
    /// Every reading the manifest no longer stands for, each worded for a person.
    OutOfStep(Vec<String>),
    /// The manifest stands nowhere, does not read, or does not hold together.
    Refused(String),
}

/// What came of writing an application's readings beside its manifest.
#[derive(Debug, PartialEq, Eq)]
pub enum Writing {
    /// Every reading went down; the application's name.
    Written(String),
    /// Why the readings did not go down, each reason worded for a person — the manifest's own
    /// failure among them, first, where it is one.
    Refused(Vec<String>),
}

/// Reads the manifest at `path`, or says why it does not read, in words for a person.
pub fn read_manifest(path: &Path) -> Result<Manifest, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|why| format!("cannot read {}: {why}", path.display()))?;
    Manifest::parse(&text).map_err(|reason| format!("{}: {reason}", path.display()))
}

/// Reads the manifest at `path` and tells which of its readings, if any, it no longer stands
/// for, writing nothing.
pub fn check_readings(path: &Path) -> Check {
    let manifest = match read_manifest(path) {
        Ok(manifest) => manifest,
        Err(reason) => return Check::Refused(reason),
    };
    let root = beside(path);
    let mut off = missing_extension(&manifest, &root);
    off.extend(missing_skills(&manifest, &root));
    off.extend(missing_prompt_files(&manifest, &root));
    for file in render(&manifest) {
        match std::fs::read_to_string(root.join(&file.path)) {
            Ok(current) if current == file.content => {}
            Ok(_) => off.push(format!("out of date: {}", file.path)),
            Err(_) => off.push(format!("missing: {}", file.path)),
        }
    }
    if off.is_empty() {
        Check::InStep
    } else {
        Check::OutOfStep(off)
    }
}

/// Reads the manifest at `path` and writes every reading it stands for beside it.
pub fn write_readings(path: &Path) -> Writing {
    let manifest = match read_manifest(path) {
        Ok(manifest) => manifest,
        Err(reason) => return Writing::Refused(vec![reason]),
    };
    let root = beside(path);
    let mut refused = missing_extension(&manifest, &root);
    refused.extend(missing_skills(&manifest, &root));
    refused.extend(missing_prompt_files(&manifest, &root));
    for file in render(&manifest) {
        let target = root.join(&file.path);
        if let Some(parent) = target.parent()
            && let Err(why) = std::fs::create_dir_all(parent)
        {
            refused.push(format!("{}: {why}", parent.display()));
            continue;
        }
        if let Err(why) = write_generated(&target, &file) {
            refused.push(format!("{}: {why}", target.display()));
        }
    }
    if refused.is_empty() {
        Writing::Written(manifest.name)
    } else {
        Writing::Refused(refused)
    }
}

/// Writes the readings of the manifest at `path`, or with `check` says which are out of step, answering as the
/// command named `command` does: what it says on its streams and the code it exits with.
pub fn answer_readings(command: &str, path: &Path, check: bool) -> ExitCode {
    let refusals = if check {
        match check_readings(path) {
            Check::InStep => return ExitCode::SUCCESS,
            Check::OutOfStep(off) => {
                for line in off {
                    println!("{line}");
                }
                return ExitCode::FAILURE;
            }
            Check::Refused(reason) => vec![reason],
        }
    } else {
        match write_readings(path) {
            Writing::Written(name) => {
                println!("{command}: wrote the declarations of {name}");
                return ExitCode::SUCCESS;
            }
            Writing::Refused(reasons) => reasons,
        }
    };
    for reason in refusals {
        eprintln!("{command}: {reason}");
    }
    ExitCode::FAILURE
}

// The store manifest the manifest names, where it does not stand beside it: the deployment would declare
// a reading that is not there.
fn missing_extension(manifest: &Manifest, root: &Path) -> Vec<String> {
    let Some(extension) = manifest.extension.as_deref() else {
        return Vec::new();
    };
    if root.join(extension).is_file() {
        return Vec::new();
    }

    vec![format!(
        "extension {extension}: it stands nowhere beside the manifest"
    )]
}

// Every skill the manifest names whose file does not stand in the checkout, which the release would carry
// without it.
fn missing_skills(manifest: &Manifest, root: &Path) -> Vec<String> {
    manifest
        .skill
        .iter()
        .filter(|skill| !root.join(&skill.dir).join(SKILL_FILE).is_file())
        .map(|skill| {
            format!(
                "skill {}: {}/{SKILL_FILE} stands nowhere",
                skill.name, skill.dir
            )
        })
        .collect()
}

// Every prompt piece whose words stand nowhere or are blank, which the brain would refuse at deployment.
fn missing_prompt_files(manifest: &Manifest, root: &Path) -> Vec<String> {
    let folder = root.join(HOLDER_FILE).with_file_name("");
    manifest
        .prompt
        .iter()
        .filter(|prompt| {
            std::fs::read_to_string(folder.join(&prompt.file))
                .map_or(true, |words| words.trim().is_empty())
        })
        .map(|prompt| {
            format!(
                "prompt {}: deploy/{} stands nowhere or is blank",
                prompt.key, prompt.file
            )
        })
        .collect()
}

// The directory the readings of a manifest at `path` stand beside.
pub(crate) fn beside(path: &Path) -> PathBuf {
    path.parent()
        .expect("a manifest that read is a file, so it stands in a folder")
        .to_path_buf()
}

// One reading down at `path`, executable where the manifest's script. The executable bit is a Unix
// permission: a platform without one runs a script by its own rule, and the bytes written there are
// the whole of the reading.
pub(crate) fn write_generated(path: &Path, file: &Generated) -> std::io::Result<()> {
    std::fs::write(path, &file.content)?;

    #[cfg(unix)]
    if file.executable {
        use std::os::unix::fs::PermissionsExt;

        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))?;
    }

    Ok(())
}
