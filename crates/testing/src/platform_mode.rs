//! The `platform-mode` step of a service's deployment, run as the deployment runs it.

use std::fmt::Debug;
use std::path::Path;
use std::process::{Command, Stdio};

/// The step's command as the declaration at `declaration` carries it, which must run before the flip.
fn step(declaration: &Path) -> String {
    let text = std::fs::read_to_string(declaration).expect("the declaration reads");
    let declared: toml::Table = toml::from_str(&text).expect("the declaration is TOML");
    let steps = declared["deploy"]["step"]
        .as_array()
        .expect("the declaration's deploy steps");
    let step = steps
        .iter()
        .find(|step| step["id"].as_str() == Some("platform-mode"))
        .expect("the platform-mode step");

    assert_eq!(
        step["phase"].as_str(),
        Some("before-flip"),
        "written before any unit of the release starts"
    );

    step["command"]
        .as_str()
        .expect("the step's command")
        .to_owned()
}

/// Fails unless the `platform-mode` step of `declaration` writes `console` where the data root holds no
/// word for the mode and leaves a written word as it stands, as `read`, the service's own reading of a
/// data root, takes it: `console` and `standalone` are the two modes it answers.
pub fn platform_mode_step<Mode: PartialEq + Debug>(
    declaration: &Path,
    read: impl Fn(&Path) -> Mode,
    console: Mode,
    standalone: Mode,
) {
    let command = step(declaration);
    let scratch = tempfile::tempdir().expect("a scratch data root");
    let root = scratch.path();
    let file = root.join("env/platform-mode");
    let deployed = || {
        let ran = Command::new("sh")
            .arg("-c")
            .arg(&command)
            .env("BMO_DATA_DIR", root)
            .stdin(Stdio::null())
            .status()
            .expect("the step runs");
        assert!(ran.success(), "the step ended {ran}");
    };
    let written = || std::fs::read_to_string(&file).expect("the mode file reads");
    let write = |word: &str| std::fs::write(&file, word).expect("the mode is written");

    deployed();
    assert_eq!(written(), "console\n", "a fresh data root");
    assert_eq!(read(root), console);

    write(" \n");
    deployed();
    assert_eq!(written(), "console\n", "a file holding no word");

    write("standalone\n");
    deployed();
    assert_eq!(written(), "standalone\n", "a written word stands");
    assert_eq!(read(root), standalone);
}
