//! The holder set a manifest's holder line stands for: the file the brain's `holder declare` reads at every
//! deployment (the brain's `docs/boundary-api.md`, 「Declarations and holders」).

use std::fmt::Write as _;

use crate::*;

/// The file a holder's set stands in, in the repository and in every release.
pub const HOLDER_FILE: &str = "deploy/brain-holder.toml";

/// The holder set, where the manifest names a holder: its key, its one row and its prompt pieces.
pub(crate) fn render_holder(m: &Manifest) -> Option<String> {
    let holder = m.holder.as_deref()?;
    let mut out = format!(
        "{GENERATED_HEAD}# This service's standing line in every agent's brain: when to reach for it. How its tools are\n\
         # called is their skill's and manual's, handed with a tool's first call in a session.\n\
         held_by = {}\n",
        quote(holder)
    );
    for memory in &m.memory {
        let _ = write!(
            out,
            "\n[[memory]]\nkey = {}\ntype = {}\ntext = {}\n",
            quote(&memory.key),
            quote(memory.kind.word()),
            quote(&memory.text)
        );
        for (name, words) in [
            ("situations", &memory.situations),
            ("matters", &memory.matters),
        ] {
            if !words.is_empty() {
                let words: Vec<String> = words.iter().map(|words| quote(words)).collect();
                let _ = writeln!(out, "{name} = [{}]", words.join(", "));
            }
        }
        if memory.always {
            out.push_str("always = true\n");
        }
        if let Some(importance) = memory.importance {
            let _ = writeln!(out, "importance = {importance}");
        }
    }
    for prompt in &m.prompt {
        let _ = write!(
            out,
            "\n[[prompt]]\nkey = {}\nline = {}\npart = {}\n",
            quote(&prompt.key),
            quote(prompt.line.word()),
            quote(&prompt.part)
        );
        if let Some(order) = prompt.order {
            let _ = writeln!(out, "order = {order}");
        }
        let when: Vec<String> = prompt.when.iter().map(|when| quote(when.word())).collect();
        let roles: Vec<String> = prompt.roles.iter().map(|role| quote(role)).collect();
        for (name, words) in [("when", when), ("roles", roles)] {
            if !words.is_empty() {
                let _ = writeln!(out, "{name} = [{}]", words.join(", "));
            }
        }
        let _ = writeln!(out, "file = {}", quote(&prompt.file));
    }
    Some(out)
}
