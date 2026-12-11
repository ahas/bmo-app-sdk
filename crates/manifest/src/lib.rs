//! The application manifest `bmo-app.toml` as every piece of the SDK reads it (docs/manifest.md): its fields, its
//! families, what each tool and input declares, the service's holder line and skills, and the branch running work
//! takes when the application is replaced. The generator renders its readings from it and the service skeleton
//! reads the same model at run time, so the two never read the manifest apart.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::Deserialize;

/// The manifest file's name at a repository's root.
pub const MANIFEST: &str = "bmo-app.toml";

/// One application's declaration, read from its `bmo-app.toml`.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// The major of this schema the manifest is written for: 1.
    pub app: u32,
    /// The application's name, the small alphabet a URL and a unit name take without quoting.
    pub name: String,
    /// One English sentence on what the application is, for unit descriptions and manifests.
    pub description: String,
    /// The prefix its environment variables carry, in capitals.
    pub env_prefix: String,
    /// The directory holding the deploy tree's link and its releases.
    pub deploy_root: String,
    /// The runtime data, kept apart from every release; a console application shares the
    /// machine's root and stands in its `data_folder` under it.
    pub data_root: String,
    /// The address the service binds: `127.0.0.1` where none is named.
    #[serde(default)]
    pub listen_host: Option<String>,
    /// The port the service answers on.
    pub service_port: u16,
    /// The address people reach the application at; required where there is a web app.
    #[serde(default)]
    pub public_url: Option<String>,
    /// The web app, present where the application brings one.
    #[serde(default)]
    pub web: Option<Web>,
    /// The console bundle, present where the application screens through the console.
    #[serde(default)]
    pub console: Option<Console>,
    /// Values only a person has, passed into the install declaration.
    #[serde(default)]
    pub input: Vec<Input>,
    /// Values the install generates, passed into the install declaration.
    #[serde(default)]
    pub token: Vec<Token>,
    /// Settings files the install writes, passed into the install declaration.
    #[serde(default)]
    pub settings: Vec<SettingsFile>,
    /// Lines the install keeps in files under the data root.
    #[serde(default)]
    pub line: Vec<Line>,
    /// Extra `Environment` lines for the service unit, as written; `~/` reads as the home.
    #[serde(default)]
    pub service_env: BTreeMap<String, String>,
    /// Extra `Environment` lines for the page server unit, as written.
    #[serde(default)]
    pub pages_env: BTreeMap<String, String>,
    /// The application's hosted tool, where it ships one.
    #[serde(default)]
    pub tool: Option<Tool>,
    /// The service's skills, each a `SKILL.md` the tool brief hands with the first call of its tools.
    #[serde(default)]
    pub skill: Vec<Skill>,
    /// The service's holder line in every agent's brain: one row at most, under its `holder`.
    #[serde(default)]
    pub memory: Vec<Memory>,
    /// The release a person's machine runs, packed as an artifact, where the application ships one.
    #[serde(default)]
    pub artifact: Option<Artifact>,
    /// What running work does when the application is replaced: run to the end where none is named.
    #[serde(default)]
    pub running_work: RunningWork,
    /// The base libraries the crate takes besides the skeleton, into the testbed's check.
    #[serde(default)]
    pub base_libraries: Vec<String>,
    /// The repository holding the shared versions the manifests and the lock hold to.
    #[serde(default)]
    pub shared_versions: Option<String>,
    /// The ledger of the Korean left in code files, where the korean sweep runs against it.
    #[serde(default)]
    pub korean_ledger: Option<String>,
    /// The addresses the personal-data rule allows, where the personal-data sweep runs.
    #[serde(default)]
    pub personal_data_allowed: Vec<String>,
    /// Lines the suite runs on a fresh tree before any unit.
    #[serde(default)]
    pub test_setup: Vec<String>,
    /// The name the install registers the service port under; `<name>.server` where none.
    #[serde(default)]
    pub port_name: Option<String>,
    /// The namespace the application's objects stand in at the account service, which its key
    /// `env/identity/<namespace>.token` names; `name` where none.
    #[serde(default)]
    pub namespace: Option<String>,
    /// The folder under the data root holding this application's own data, where the root is
    /// the machine's shared one. Removal takes the folder and never the shared root.
    #[serde(default)]
    pub data_folder: Option<String>,
    /// Where the repository's checkout stands on the machine, the line removal takes from
    /// the checkout register.
    #[serde(default)]
    pub checkout: Option<String>,
    /// The key its brain holder set is held by: the set, rendered from its `[[memory]]` into
    /// `deploy/brain-holder.toml`, is declared at every deployment and withdrawn on removal.
    #[serde(default)]
    pub holder: Option<String>,
    /// The store manifest that describes this service as a built-in extension, standing beside this
    /// manifest: `extension = "bmo-extension.toml"`. Its deployment declares it once the service
    /// answers ready and its removal withdraws it. Where none is named the service stands no
    /// extension in the store.
    #[serde(default)]
    pub extension: Option<String>,
    /// The words of the application's own binary that bring the deployed settings an earlier install
    /// wrote to what the release reads, run from the release before the flip at every deployment:
    /// `settle = "settle-settings"`. Where none is named no settings are settled.
    #[serde(default)]
    pub settle: Option<String>,
}

/// The web app half of an application: a page server beside the service.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Web {
    /// The port the page server answers on, on the loopback alone.
    pub pages_port: u16,
    /// The port a person's `nuxi dev` takes.
    pub dev_port: u16,
}

/// Where the console bundle is built: inside the release before the flip, or during the
/// build and written into the release being built.
#[derive(Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Built {
    #[default]
    Deploy,
    Build,
}

/// The console half of an application: the bundle the service serves into the console.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Console {
    /// The folder holding the bundle's sources, outside any package workspace.
    pub project: String,
    /// The command that lays the bundle's locked packages.
    pub install: String,
    /// The command that builds the bundle.
    #[serde(default = "default_bundle")]
    pub bundle: String,
    /// Where the bundle is built.
    #[serde(default)]
    pub built: Built,
    /// For `built = "build"`: the variable naming where in the release the bundle goes.
    #[serde(default)]
    pub release_out: Option<String>,
    /// The project's check script, where the testbed's declaration names it.
    #[serde(default)]
    pub check_script: Option<String>,
    /// The bundle is typechecked as a static step too.
    #[serde(default)]
    pub typecheck: bool,
    /// The service answers `console-reach` and the deployment probes the console face.
    #[serde(default)]
    pub reach: bool,
    /// The screen is an app on the delegation chain, published from the release.
    #[serde(default)]
    pub publish: bool,
}

impl Console {
    /// The variable a bundle built during the build travels its place in. Only `built = "build"`
    /// asks it, and the manifest's check refuses such a bundle that names none.
    pub fn release_out(&self) -> &str {
        self.release_out
            .as_deref()
            .expect("a bundle built during the build names release_out: the manifest's check refuses one without")
    }
}

pub fn default_bundle() -> String {
    "bun run bundle".into()
}

/// A value the install generates and keeps under the data root.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Token {
    pub name: String,
    pub file: String,
    #[serde(default)]
    pub bytes: Option<u64>,
    #[serde(default)]
    pub encoding: Option<String>,
}

/// A settings file the install writes from its declared text whole.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsFile {
    pub file: String,
    pub text: String,
}

/// One line the install keeps in a file under the data root.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub file: String,
    pub key: String,
    pub value: String,
}

/// The application's hosted tool (docs/manifest.md).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tool {
    /// The registered name, what the tool host and the removal find it by.
    pub name: String,
    /// The folder holding its manifest, manual and schemas; `tools/<name>` where none.
    #[serde(default)]
    pub dir: Option<String>,
    /// The executable placed for it; the service's own binary where none.
    #[serde(default)]
    pub binary: Option<String>,
    /// The label it registers under; its name where none.
    #[serde(default)]
    pub service: Option<String>,
    /// The capability its entries ask; `room.tools` where none.
    #[serde(default)]
    pub capability: Option<String>,
    /// The deployment runs the service's `tool-env` verb before the flip.
    #[serde(default)]
    pub env: bool,
}

impl Tool {
    pub fn dir(&self) -> String {
        self.dir
            .clone()
            .unwrap_or_else(|| format!("tools/{}", self.name))
    }

    pub fn binary<'a>(&'a self, application: &'a str) -> &'a str {
        self.binary.as_deref().unwrap_or(application)
    }

    pub fn service(&self) -> &str {
        self.service.as_deref().unwrap_or(&self.name)
    }

    pub fn capability(&self) -> &str {
        self.capability.as_deref().unwrap_or("room.tools")
    }
}

/// A value only a person has, declared the way the install declaration declares it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub name: String,
    /// Where it is kept under the data root.
    pub file: String,
    /// What it is and where a person finds it, in English.
    pub what: String,
    #[serde(default)]
    pub secret: bool,
    #[serde(default)]
    pub optional: bool,
    #[serde(default)]
    pub default: Option<String>,
}

/// The release a person's machine runs, packed whole on the building machine (bmo-testbed's `docs/artifacts.md`):
/// the binaries, and beside them the release's folders and files it keeps and the runtimes it carries.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Artifact {
    /// The release's folders and files the artifact keeps beside the binaries.
    pub keep: Vec<String>,
    /// The runtimes the artifact carries, so the machine that runs it installs none.
    #[serde(default)]
    pub runtimes: Vec<String>,
}

impl Artifact {
    /// Whether the artifact carries the runtime `name`.
    pub fn carries(&self, name: &str) -> bool {
        self.runtimes.iter().any(|runtime| runtime == name)
    }
}

/// One skill of the service: the `SKILL.md` in `dir`, which the release carries in its deploy tree, handed to a
/// session by the tool brief with the first call of any of the service's tools.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Skill {
    /// The skill's name, in the small alphabet, the last folder of its `dir`.
    pub name: String,
    /// The folder holding its `SKILL.md`, a `skills/<name>` folder of the repository.
    pub dir: String,
}

/// The file of a skill's folder the tool brief reads.
pub const SKILL_FILE: &str = "SKILL.md";

/// The type a holder row is: a guide to follow, or a thing to verify each time.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MemoryType {
    Tip,
    Check,
}

impl MemoryType {
    /// The word the brain files the type under.
    pub fn word(self) -> &'static str {
        match self {
            Self::Tip => "tip",
            Self::Check => "check",
        }
    }
}

/// The service's holder line: one row every agent's brain holds under the service's `holder`, saying when to
/// reach for the service. How its tools are called is their skill's and manual's, never this line's.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Memory {
    /// The row's key, `<holder>.<word>`, unique in a brain across every holder.
    pub key: String,
    /// What kind of row it is.
    #[serde(rename = "type")]
    pub kind: MemoryType,
    /// The situation that calls for the service, in a few English words.
    pub recall_condition: String,
    /// What to do in it, one English sentence.
    pub text: String,
    /// The row's importance, the brain's default where none is named.
    #[serde(default)]
    pub importance: Option<i64>,
}

/// The branch running work takes when a change meets it: the one the application declares for its own
/// replacement, and the one a change verb's answer names.
#[derive(Clone, Copy, Debug, Default, Deserialize, serde::Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum RunningWork {
    /// What runs finishes as it started, and the change holds from the next run.
    #[default]
    RunToEnd,
    /// Where running work cannot go on, it ends at a checkpoint the next run takes up.
    GracefulResume,
    /// Running work is ended: only on an explicit order to stop, or where going on is unsafe.
    Stop,
}

impl RunningWork {
    /// The word the manifest and the answers carry.
    pub fn word(self) -> &'static str {
        match self {
            Self::RunToEnd => "run-to-end",
            Self::GracefulResume => "graceful-resume",
            Self::Stop => "stop",
        }
    }
}

/// Whether a word is in the small alphabet names are kept in.
pub fn small_alphabet(word: &str) -> bool {
    !word.is_empty()
        && word
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// The family a manifest declares, which decides what the readings carry.
#[derive(Debug, PartialEq, Eq)]
pub enum Family<'a> {
    Web(&'a Web),
    Console(&'a Console),
    Plain,
}

impl Manifest {
    /// Reads a manifest from text, refusing a file that does not hold together.
    pub fn parse(text: &str) -> Result<Self, String> {
        let manifest: Manifest = toml::from_str(text).map_err(|error| error.to_string())?;
        manifest.check()?;
        Ok(manifest)
    }

    pub fn check(&self) -> Result<(), String> {
        if self.app != 1 {
            return Err(format!(
                "app = {} is not schema major 1, which is all this generator reads",
                self.app
            ));
        }
        if !small_alphabet(&self.name) {
            return Err(format!(
                "name {:?} is not in the small alphabet every reader finds it by",
                self.name
            ));
        }
        if let Some(namespace) = &self.namespace
            && !small_alphabet(namespace)
        {
            return Err(format!(
                "namespace {namespace:?} is not in the small alphabet every reader finds it by"
            ));
        }
        if self.env_prefix.is_empty()
            || !self
                .env_prefix
                .bytes()
                .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
        {
            return Err(format!("env_prefix {:?} is not capitals", self.env_prefix));
        }
        for root in [&self.deploy_root, &self.data_root] {
            if !root.starts_with("~/") && !root.starts_with('/') {
                return Err(format!(
                    "root {root:?} stands under neither the home nor the root"
                ));
            }
        }
        match (&self.web, &self.console) {
            (Some(_), Some(_)) => {
                return Err(
                    "an application declares at most one half: [web] and [console] together is none's family"
                        .into(),
                );
            }
            (Some(web), None) => {
                if web.pages_port == self.service_port || web.dev_port == self.service_port {
                    return Err("every port an application stands on is its own".into());
                }
                if self.public_url.is_none() {
                    return Err("a web app needs public_url, the address people reach it at".into());
                }
            }
            (None, Some(console)) => {
                if console.project.is_empty() || console.install.is_empty() {
                    return Err(
                        "a console half names its project and the command that lays its packages"
                            .into(),
                    );
                }
                if console.built == Built::Build && console.release_out.is_none() {
                    return Err(
                        "a bundle built during the build names release_out, the variable the release's place travels in".into(),
                    );
                }
            }
            _ => {}
        }
        if let Some(tool) = &self.tool
            && !small_alphabet(&tool.name)
        {
            return Err(format!(
                "tool name {:?} is not in the small alphabet the tool host files it by",
                tool.name
            ));
        }
        if let Some(port_name) = &self.port_name
            && (!port_name.ends_with(".server") || port_name.len() <= ".server".len())
        {
            return Err(format!(
                "port_name {port_name:?} is not a name of the shape <key>.server"
            ));
        }
        if let Some(settle) = &self.settle
            && settle.trim().is_empty()
        {
            return Err(
                "settle names the words of the application's binary that settle its settings, and is empty"
                    .into(),
            );
        }
        self.check_holder()?;
        if let Some(extension) = &self.extension
            && extension != "bmo-extension.toml"
        {
            return Err(format!(
                "extension {extension:?} is the one store manifest every application holds, named bmo-extension.toml"
            ));
        }
        for skill in &self.skill {
            if !small_alphabet(&skill.name) {
                return Err(format!(
                    "skill name {:?} is not in the small alphabet the tool brief finds it by",
                    skill.name
                ));
            }
            let folder = format!("skills/{}", skill.name);
            if skill.dir != folder && !skill.dir.ends_with(&format!("/{folder}")) {
                return Err(format!(
                    "skill {} stands in {:?}, where the tool brief reads a {folder} folder",
                    skill.name, skill.dir
                ));
            }
        }
        Ok(())
    }

    // The holder line: one row under the holder's own key, saying a situation and what to do in it, and a holder
    // that holds a line.
    fn check_holder(&self) -> Result<(), String> {
        let Some(holder) = &self.holder else {
            if self.memory.is_empty() {
                return Ok(());
            }
            return Err(
                "a [[memory]] row is held by the service's holder, and no holder is named".into(),
            );
        };
        if !small_alphabet(holder) {
            return Err(format!(
                "holder {holder:?} is not in the small alphabet a key is kept in"
            ));
        }
        let [memory] = self.memory.as_slice() else {
            return Err(format!(
                "holder {holder} holds one line in every agent's brain, and the manifest names {} [[memory]] rows",
                self.memory.len()
            ));
        };
        if !memory.key.starts_with(&format!("{holder}.")) || memory.key.len() <= holder.len() + 1 {
            return Err(format!(
                "memory key {:?} is not the holder's own, {holder}.<word>",
                memory.key
            ));
        }
        if memory.recall_condition.trim().is_empty() || memory.text.trim().is_empty() {
            return Err(format!(
                "memory {} names the situation and what to do in it, and one of them is empty",
                memory.key
            ));
        }
        Ok(())
    }

    pub fn family(&self) -> Family<'_> {
        match (&self.web, &self.console) {
            (Some(web), None) => Family::Web(web),
            (None, Some(console)) => Family::Console(console),
            _ => Family::Plain,
        }
    }

    pub fn service_unit(&self) -> String {
        format!("{}.service", self.name)
    }

    pub fn pages_unit(&self) -> Option<String> {
        self.web
            .as_ref()
            .map(|_| format!("{}-pages.service", self.name))
    }

    /// The address people reach a web app at. Only a web app's readings ask it, and `check`
    /// refuses a web app that names none.
    pub fn web_public_url(&self) -> &str {
        self.public_url
            .as_deref()
            .expect("a web app names public_url: the manifest's check refuses one without")
    }

    /// The address the service binds.
    pub fn listen(&self) -> String {
        format!(
            "{}:{}",
            self.listen_host
                .clone()
                .unwrap_or_else(|| "127.0.0.1".into()),
            self.service_port
        )
    }

    /// The namespace the application's objects stand in at the account service.
    pub fn namespace(&self) -> &str {
        self.namespace.as_deref().unwrap_or(&self.name)
    }

    /// The name the install registers the service port under.
    pub fn port_key(&self) -> String {
        self.port_name
            .clone()
            .unwrap_or_else(|| format!("{}.server", self.name))
    }

    pub fn home_paths(&self) -> (String, String) {
        (
            self.deploy_root.replace("~/", "%h/"),
            self.data_root.replace("~/", "%h/"),
        )
    }

    pub fn env_lines(&self, extra: &BTreeMap<String, String>) -> String {
        let mut lines = String::new();
        for (key, value) in extra {
            let _ = writeln!(lines, "Environment={key}={}", value.replace("~/", "%h/"));
        }
        lines
    }

    /// The unit names a restart takes, spaced.
    pub fn units_line(&self) -> String {
        match self.pages_unit() {
            Some(pages) => format!("{} {}", self.service_unit(), pages),
            None => self.service_unit(),
        }
    }

    /// Whether the service declares a holder set, which its `deploy/brain-holder.toml` reading holds.
    pub fn holds(&self) -> bool {
        self.holder.is_some()
    }

    /// The data root's file the console unit waits on before it starts.
    pub fn settings_condition(&self) -> Option<String> {
        if !matches!(self.family(), Family::Console(_)) {
            return None;
        }
        let first = self.settings.first()?;
        Some(format!(
            "{}/{}",
            self.data_root.replace("~/", "%h/"),
            first.file
        ))
    }
}
