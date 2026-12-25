//! The holder set a manifest's holder line stands for: the file the brain's `holder declare` reads at every
//! deployment (the brain's `docs/boundary-api.md`, 「Declarations and holders」).

use std::fmt::Write as _;

use crate::*;

/// The file a holder's set stands in, in the repository and in every release.
pub const HOLDER_FILE: &str = "deploy/brain-holder.toml";

/// The holder set, where the manifest names a holder: its key and its one row.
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
        if let Some(condition) = &memory.recall_condition {
            let _ = writeln!(out, "recall_condition = {}", quote(condition));
        }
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
    Some(out)
}
