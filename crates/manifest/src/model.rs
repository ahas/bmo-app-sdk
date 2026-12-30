//! The manifest's structs and enums, as its TOML is read into them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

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
    /// The service's pieces of the agents' prompts, held by its `holder`.
    #[serde(default)]
    pub prompt: Vec<Prompt>,
    /// The release a person's machine runs, packed as an artifact, where the application ships one.
    #[serde(default)]
    pub artifact: Option<Artifact>,
    /// What the service tells the account service it offers, where it plugs in (docs/attach.md).
    #[serde(default)]
    pub attach: Option<Offer>,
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
    /// Whether the personal-data sweep runs where no address is allowed.
    #[serde(default)]
    pub personal_data: bool,
    /// The addresses the personal-data rule allows, where the personal-data sweep runs.
    #[serde(default)]
    pub personal_data_allowed: Vec<String>,
    /// The application's own line rules, into the testbed's `rules` sweep.
    #[serde(default)]
    pub check_rule: Vec<CheckRule>,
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
    /// The key its brain holder set is held by: the set, rendered from its `[[memory]]` and `[[prompt]]` into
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

/// One rule the testbed's `rules` sweep refuses a line by.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckRule {
    pub id: String,
    pub files: Vec<String>,
    #[serde(default)]
    pub except: Vec<String>,
    pub line: String,
    pub why: String,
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

fn default_bundle() -> String {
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
    /// The situations that call for the service, each a broad frame in English words.
    #[serde(default)]
    pub situations: Vec<String>,
    /// The matters that call for it, each in English words; a row naming one attaches by its matters alone.
    #[serde(default)]
    pub matters: Vec<String>,
    /// Whether the row stands before every turn.
    #[serde(default)]
    pub always: bool,
    /// What to do in it, one English sentence.
    pub text: String,
    /// The row's importance, the brain's default where none is named.
    #[serde(default)]
    pub importance: Option<i64>,
}

/// The launch line a piece of prompt text goes into.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PromptLine {
    Chat,
    Worker,
}

impl PromptLine {
    /// The word the brain files the line under.
    pub fn word(self) -> &'static str {
        match self {
            Self::Chat => "chat",
            Self::Worker => "worker",
        }
    }
}

/// A moment a piece is held to: the part a session takes in a live talk.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum PromptWhen {
    TalkApart,
    TalkWorking,
    TalkBeside,
}

impl PromptWhen {
    /// The word the brain files the moment under.
    pub fn word(self) -> &'static str {
        match self {
            Self::TalkApart => "talk-apart",
            Self::TalkWorking => "talk-working",
            Self::TalkBeside => "talk-beside",
        }
    }
}

/// One piece of the service's prompt text, its words in a file of their own.
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Prompt {
    /// The piece's key, `<holder>.<word>`.
    pub key: String,
    pub line: PromptLine,
    /// The place in the line's prompt the piece stands at, in the composer's words.
    pub part: String,
    /// Where it stands among the pieces of one place, lowest first.
    #[serde(default)]
    pub order: Option<i64>,
    /// The moments it is held to; every moment where none is named.
    #[serde(default)]
    pub when: Vec<PromptWhen>,
    /// The roles it is held to; every role where none is named.
    #[serde(default)]
    pub roles: Vec<String>,
    /// Where the words stand, from the holder set's folder.
    pub file: String,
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

/// The family a manifest declares, which decides what the readings carry.
#[derive(Debug, PartialEq, Eq)]
pub enum Family<'a> {
    Web(&'a Web),
    Console(&'a Console),
    Plain,
}

/// What a service offers, as its attachment states it beside its address (docs/attach.md).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    /// The service's name by language.
    pub name: BTreeMap<String, String>,
    pub icon: String,
    /// The kinds of thing others may link to.
    #[serde(default)]
    pub links: Vec<LinkKind>,
    /// The slots the service fills.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fills: Vec<Fill>,
    /// The console section that opens the service's screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub section: Option<Section>,
    /// The path called as an account or a unit is deleted for good.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removal: Option<String>,
    /// The fixed sentences the service shows people, by key and then language.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub words: BTreeMap<String, BTreeMap<String, String>>,
}

/// A slot a service fills.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Fill {
    /// The slot's name, `<owner>/<name>`.
    pub slot: String,
    /// What the slot's user is told besides, read by the slot's own contract.
    #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
    pub settings: serde_json::Map<String, serde_json::Value>,
}

/// What a person holds on a section until an administrator says otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SectionDefault {
    Read,
    None,
}

/// The console section that opens a service's screen.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub id: String,
    pub default: SectionDefault,
    /// Whether a call that changes something asks to write the section.
    #[serde(default)]
    pub writes: bool,
    /// The paths that do not ask the section.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub open: Vec<String>,
}

/// One kind a service lets others link to.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LinkKind {
    pub kind: String,
    /// The kind's name by language.
    pub name: BTreeMap<String, String>,
    pub icon: String,
    /// Whether it asks for a tab of its own.
    #[serde(default)]
    pub tab: bool,
}
