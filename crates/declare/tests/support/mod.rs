//! The manifest examples every module reads, the readings taken from them, and a scratch machine a generated
//! script runs on.

use std::path::{Path, PathBuf};

use bmo_app_declare::{Manifest, render};

pub const WEB_MANIFEST: &str = r#"
app = 1
name = "qa-widget"
description = "A widget, kept for a test"
env_prefix = "WIDGET"
deploy_root = "~/.local/share/qa-widget"
data_root = "~/.local/share/qa-widget-data"
service_port = 7550
holder = "widget"
public_url = "https://widget.example"
service_env = { WIDGET_KEY_FILE = "~/.local/share/bmo/data/env/widget-key" }
pages_env = { NUXT_PUBLIC_GOOGLE_SITE_VERIFICATION = "" }

[web]
pages_port = 7551
dev_port = 3550

[tool]
name = "widget"

[[input]]
name = "widget-key"
file = "env/widget-key"
what = "The service key only a person has."
secret = true
optional = true

[[skill]]
name = "widget-usage"
dir = "skills/widget-usage"

[[memory]]
key = "widget.when"
type = "check"
recall_condition = "a widget to make or read"
text = "A widget request goes to the widget service."
importance = 7
"#;

/// A console application standing as the platform's console family declares itself: the
/// bundle's project and build, the install's tokens, settings and lines, a tool of its own
/// and the machine's shared data root.
pub const CONSOLE_MANIFEST: &str = r#"
app = 1
name = "qa-console"
description = "A console screen kept for a test"
env_prefix = "QA_CONSOLE"
deploy_root = "~/.local/share/qa-console"
data_root = "~/.local/share/bmo/data"
data_folder = "qa-console"
service_port = 7560
port_name = "console.server"
checkout = "~/repos/ahas/bmo/services/console"
base_libraries = ["bmo-console-face"]
shared_versions = "bmo-chat"
korean_ledger = "korean-ledger.json"
personal_data_allowed = ["dev@example"]
test_setup = ["cd client && bun install --frozen-lockfile"]

[console]
project = "client"
install = "bun install --frozen-lockfile"
check_script = "check"
built = "build"
release_out = "QA_CONSOLE_OUT"
typecheck = true
reach = true
publish = true

[tool]
name = "console-helper"
dir = "tools/console"
binary = "console-tool"
env = true

[[token]]
name = "console.service"
file = "env/console-service.token"

[[token]]
name = "console.secrets"
file = "env/console-secrets.key"
bytes = 32
encoding = "base64"

[[settings]]
file = "env/console.toml"
text = """
[server]
listen = "127.0.0.1:{{port.console.server}}"
token = "{{token.console.service}}"

[store]
path = "{{data_root}}/qa-console/console.db"
"""

[[line]]
file = "env/web-console.env"
key = "CONSOLE_ADDRESS"
value = "http://127.0.0.1:{{port.console.server}}"
"#;

pub fn generated_for(manifest: &str, path: &str) -> String {
    let manifest = Manifest::parse(manifest).expect("the manifest reads");
    render(&manifest)
        .into_iter()
        .find(|file| file.path == path)
        .unwrap_or_else(|| panic!("no reading stands at {path}"))
        .content
}

pub fn generated(path: &str) -> String {
    generated_for(WEB_MANIFEST, path)
}

/// The console manifest with `lines` standing among its top-level keys.
pub fn console_with(lines: &str) -> String {
    CONSOLE_MANIFEST.replacen(
        "data_folder = \"qa-console\"\n",
        &format!("data_folder = \"qa-console\"\n{lines}"),
        1,
    )
}

/// A scratch folder of one test's own, gone when the test ends.
pub struct Scratch(PathBuf);

impl Scratch {
    pub fn new(name: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("bmo-app-declare-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&root).expect("a scratch root");
        Self(root)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A machine that is a scratch home: the commands a generated script reaches for are stand-ins that record
/// how they were called, and nothing of the real environment passes in.
#[cfg(unix)]
pub struct Machine {
    root: Scratch,
}

#[cfg(unix)]
impl Machine {
    pub fn new(name: &str) -> Self {
        let machine = Self {
            root: Scratch::new(name),
        };
        for command in ["systemctl", "bmo", "curl"] {
            machine.stand_in(&machine.root.path().join("bin").join(command));
        }
        std::fs::create_dir_all(machine.home()).expect("a scratch home");
        machine
    }

    pub fn home(&self) -> PathBuf {
        self.root.path().join("home")
    }

    /// The data root `BMO_DATA_DIR` names.
    pub fn data(&self) -> PathBuf {
        self.home().join(".local/share/bmo/data")
    }

    // A link to the committed stand-in: a script written here could be refused as busy while another test forks.
    pub fn stand_in(&self, at: &Path) {
        std::fs::create_dir_all(at.parent().expect("a folder")).expect("the stand-in's folder");
        let stand_in = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/stand-in.sh");
        std::os::unix::fs::symlink(stand_in, at).expect("a stand-in");
    }

    pub fn file(&self, path: &str) -> PathBuf {
        let at = self.home().join(path);
        std::fs::create_dir_all(at.parent().expect("a folder")).expect("its folder");
        std::fs::write(&at, "kept\n").expect("a file");
        at
    }

    /// The stand-ins' calls since the machine was made, one a line.
    pub fn calls(&self) -> String {
        std::fs::read_to_string(self.root.path().join("calls")).unwrap_or_default()
    }

    /// What the stand-ins were handed on standard input.
    pub fn input(&self) -> String {
        std::fs::read_to_string(self.root.path().join("calls.input")).unwrap_or_default()
    }

    /// `sh` with `args`, standing in the home.
    pub fn sh(&self, args: &[&str]) -> std::process::Output {
        std::process::Command::new("sh")
            .args(args)
            .current_dir(self.home())
            .env_clear()
            .env("HOME", self.home())
            .env("BMO_DATA_DIR", self.data())
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", self.root.path().join("bin").display()),
            )
            .env("STAND_IN_CALLS", self.root.path().join("calls"))
            .output()
            .expect("sh runs")
    }

    /// The removal script the manifest stands for, run with `args`.
    pub fn remove(&self, manifest: &str, args: &[&str]) -> std::process::Output {
        let script = self.root.path().join("remove.sh");
        std::fs::write(&script, generated_for(manifest, "scripts/remove.sh")).expect("the script");
        let script = script.to_str().expect("a scratch path in UTF-8");
        self.sh(&[&[script], args].concat())
    }
}
