//! The words of an attachment, read from one TOML file a language.

use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pack {
    name: String,
    words: BTreeMap<String, String>,
}

/// An offer's `name` by language and its `words` by key and then language.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Packs {
    pub name: BTreeMap<String, String>,
    pub words: BTreeMap<String, BTreeMap<String, String>>,
}

/// Reads each `(language, text)` pack.
pub fn read_packs(packs: &[(&str, &str)]) -> Result<Packs, String> {
    let mut read = Packs::default();
    for (language, text) in packs {
        let pack: Pack = toml::from_str(text)
            .map_err(|why| format!("the {language} words do not read: {why}"))?;
        read.name.insert((*language).to_owned(), pack.name);
        for (key, sentence) in pack.words {
            read.words
                .entry(key)
                .or_default()
                .insert((*language).to_owned(), sentence);
        }
    }
    Ok(read)
}
