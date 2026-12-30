//! Reading a manifest and refusing one that does not hold together.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

use crate::*;

/// Whether a word is in the small alphabet names are kept in.
pub fn small_alphabet(word: &str) -> bool {
    !word.is_empty()
        && word
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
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
        self.check_names()?;
        self.check_family()?;
        self.check_tool()?;
        if let Some(settle) = &self.settle
            && settle.trim().is_empty()
        {
            return Err(
                "settle names the words of the application's binary that settle its settings, and is empty"
                    .into(),
            );
        }
        self.check_holder()?;
        self.check_attach()?;
        if let Some(extension) = &self.extension
            && extension != "bmo-extension.toml"
        {
            return Err(format!(
                "extension {extension:?} is the one store manifest every application holds, named bmo-extension.toml"
            ));
        }
        self.check_skills()
    }

    // The name, the namespace, the variables' prefix and the two roots.
    fn check_names(&self) -> Result<(), String> {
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
        Ok(())
    }

    // The one half an application declares, and what that half needs.
    fn check_family(&self) -> Result<(), String> {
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
        Ok(())
    }

    // The hosted tool's name and the name its port is registered under.
    fn check_tool(&self) -> Result<(), String> {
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
        Ok(())
    }

    fn check_attach(&self) -> Result<(), String> {
        let Some(offer) = &self.attach else {
            return Ok(());
        };
        check_named("attach", &offer.name, &offer.icon)?;
        let mut kinds = BTreeSet::new();
        for link in &offer.links {
            if !small_alphabet(&link.kind) || !kinds.insert(&link.kind) {
                return Err(format!(
                    "attach link kind {:?} is not a word of the small alphabet named once",
                    link.kind
                ));
            }
            check_named(
                &format!("attach link {}", link.kind),
                &link.name,
                &link.icon,
            )?;
        }
        Ok(())
    }

    fn check_skills(&self) -> Result<(), String> {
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

    // The holder set: one row under the holder's own key, saying a situation and what to do in it, a holder
    // that holds a line, and its pieces of prompt text.
    fn check_holder(&self) -> Result<(), String> {
        let Some(holder) = &self.holder else {
            if self.memory.is_empty() && self.prompt.is_empty() {
                return Ok(());
            }
            return Err(
                "a [[memory]] row or a [[prompt]] piece is held by the service's holder, and no holder is named"
                    .into(),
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
        if !own_key(holder, &memory.key) {
            return Err(format!(
                "memory key {:?} is not the holder's own, {holder}.<word>",
                memory.key
            ));
        }
        let ties = || memory.situations.iter().chain(&memory.matters);
        if (!memory.always && ties().next().is_none())
            || ties().any(|words| words.trim().is_empty())
            || memory.text.trim().is_empty()
        {
            return Err(format!(
                "memory {} names when it is needed and what to do then, and one of them is empty",
                memory.key
            ));
        }
        self.check_prompts(holder)
    }

    // Each piece under a key of the holder's own, at a named place, its words in a file inside the set's folder.
    fn check_prompts(&self, holder: &str) -> Result<(), String> {
        let mut keys = BTreeSet::new();
        for prompt in &self.prompt {
            let key = &prompt.key;
            if !own_key(holder, key) || !keys.insert(key) {
                return Err(format!(
                    "prompt key {key:?} is not the holder's own, {holder}.<word>, named once"
                ));
            }
            if !small_alphabet(&prompt.part)
                || !prompt.roles.iter().all(|role| small_alphabet(role))
            {
                return Err(format!(
                    "prompt {key} names its part and roles in the small alphabet"
                ));
            }
            let inside = Path::new(&prompt.file)
                .components()
                .all(|part| matches!(part, Component::Normal(_) | Component::CurDir));
            if prompt.file.trim().is_empty() || !inside {
                return Err(format!(
                    "prompt {key}: file {:?} is no path inside the holder set's folder",
                    prompt.file
                ));
            }
        }
        Ok(())
    }
}

// Whether a key is `<holder>.<word>`.
fn own_key(holder: &str, key: &str) -> bool {
    key.strip_prefix(holder)
        .and_then(|rest| rest.strip_prefix('.'))
        .is_some_and(|word| !word.is_empty())
}

// A name by language holds English and no empty word, and the icon stands.
fn check_named(what: &str, name: &BTreeMap<String, String>, icon: &str) -> Result<(), String> {
    if !name.contains_key("en") || name.values().any(|word| word.trim().is_empty()) {
        return Err(format!(
            "{what} names itself by language, en among them, with no empty word"
        ));
    }
    if icon.trim().is_empty() {
        return Err(format!("{what} names no icon"));
    }
    Ok(())
}
