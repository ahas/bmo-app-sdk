//! The world every test of the command stands in: its own folder under the machine's
//! temporary directory, with a home, a data root, a checkout register and a bin of its own,
//! so no run ever reaches the real machine's register. The folder is taken down whole when
//! the world ends.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// A service-only application manifest, the least one the generator takes.
pub const MANIFEST: &str = r#"app = 1
name = "qa-applet"
description = "An applet kept for a test"
env_prefix = "APPLET"
deploy_root = "~/.local/share/qa-applet"
data_root = "~/.local/share/qa-applet-data"
service_port = 7700
"#;

/// The world, and the places inside it the command is told to read.
pub struct World {
    pub root: PathBuf,
    pub home: PathBuf,
    pub data: PathBuf,
    pub bin: PathBuf,
    pub register: PathBuf,
}

impl World {
    /// A fresh world named for its test; whatever stood under that name before is gone.
    pub fn new(name: &str) -> World {
        let root = std::env::temp_dir().join(format!("bmo-app-test-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let world = World {
            home: root.join("home"),
            data: root.join("data"),
            bin: root.join("bin"),
            register: root.join("checkouts.toml"),
            root,
        };
        for place in [&world.home, &world.data, &world.bin] {
            fs::create_dir_all(place).expect("the world stands");
        }
        world
    }

    /// The world's `PATH`: its own bin first, where stubs stand, the system's folders after.
    fn path(&self) -> String {
        format!("{}:/usr/bin:/bin", self.bin.display())
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// The machine's register over these paths, written as one `checkouts` list.
pub fn register(world: &World, entries: &[String]) {
    let lines: Vec<String> = entries
        .iter()
        .map(|entry| format!("  \"{entry}\","))
        .collect();
    fs::write(
        &world.register,
        format!("checkouts = [\n{}\n]\n", lines.join("\n")),
    )
    .expect("the register is written");
}

/// A registered checkout as an application: its folder and its manifest. The readings stand
/// once a verb writes them.
pub fn application(world: &World, dir_name: &str, manifest: &str) -> PathBuf {
    let checkout = world.root.join(dir_name);
    fs::create_dir_all(&checkout).expect("the checkout stands");
    fs::write(checkout.join(bmo_app_declare::MANIFEST), manifest).expect("the manifest is written");
    checkout
}

/// An application under its own name, as the manifest's name matches the test's.
pub fn named_application(world: &World, name: &str) -> PathBuf {
    let manifest = MANIFEST.replace("qa-applet", name);
    application(world, name, &manifest)
}

/// Stands an executable shell script at `place` answering with `code`.
pub fn stub_script(place: &Path, body: &str) {
    fs::create_dir_all(place.parent().expect("the script has a folder"))
        .expect("the script's folder stands");
    // A child writes it: a descriptor of this process's own would be inherited by another test's
    // fork, and running the script would then fail with "Text file busy".
    let mut writer = Command::new("sh")
        .args(["-c", "cat > \"$1\" && chmod 755 \"$1\"", "sh"])
        .arg(place)
        .stdin(Stdio::piped())
        .spawn()
        .expect("the writer starts");
    writer
        .stdin
        .take()
        .expect("the writer's input")
        .write_all(format!("#!/bin/sh\n{body}\n").as_bytes())
        .expect("the script is sent");
    assert!(writer.wait().expect("the writer ends").success());
}

/// A stand-in SDK checkout standing at a set index's `base/app-sdk`: the scaffold stub records
/// the words it was sent, one a line, and ends with `code`.
pub fn fake_sdk(world: &World, code: i32) -> (PathBuf, PathBuf) {
    fake_sdk_at(world, &world.root.join("base/app-sdk"), code)
}

/// The same stand-in SDK checkout standing at the given folder, wherever that is.
pub fn fake_sdk_at(world: &World, sdk: &Path, code: i32) -> (PathBuf, PathBuf) {
    fs::create_dir_all(sdk.join("bin")).expect("the sdk stands");
    fs::write(sdk.join("Cargo.toml"), "[workspace]\nmembers = []\n")
        .expect("the manifest is written");
    let record = world.root.join("scaffold-args.txt");
    stub_script(
        &sdk.join("bin/new-app.sh"),
        &format!(
            "printf '%s\\n' \"$@\" > '{}'\nexit {code}",
            record.display()
        ),
    );
    (sdk.to_path_buf(), record)
}

/// A run of the command and what it left behind.
pub struct Run {
    pub code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// The command run with these words inside `place`, in the world's element.
pub fn run(words: &[&str], world: &World, place: &Path) -> Run {
    run_with(words, world, place, &[])
}

/// The command run with these words, with further environment over the world's own.
pub fn run_with(words: &[&str], world: &World, place: &Path, extra: &[(&str, PathBuf)]) -> Run {
    let mut command = command(words, world, place);
    for (name, value) in extra {
        command.env(name, value);
    }
    answer(&mut command)
}

/// The command run with these words, with these variables taken out of the world's own.
pub fn run_without(words: &[&str], world: &World, place: &Path, removed: &[&str]) -> Run {
    let mut command = command(words, world, place);
    for name in removed {
        command.env_remove(name);
    }
    answer(&mut command)
}

fn command(words: &[&str], world: &World, place: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_bmo-app"));
    command
        .args(words)
        .current_dir(place)
        .env("HOME", &world.home)
        .env("BMO_DATA_DIR", &world.data)
        .env("BMO_TESTBED_CHECKOUTS", &world.register)
        .env_remove("BMO_APP_SDK")
        .env("PATH", world.path());
    command
}

fn answer(command: &mut Command) -> Run {
    let answered = command.output().expect("the command runs");
    Run {
        code: answered.status.code(),
        stdout: String::from_utf8_lossy(&answered.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&answered.stderr).into_owned(),
    }
}
