//! A service's own binary answering as the tool, each entry registered beside its own answer. The registry
//! and what an entry is called with, `C`, are the service's.

use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::Pin;

use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::PROTOCOL;

/// One session's record, as much of it as an entry tool reads.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    #[serde(default)]
    pub holder_name: String,
    #[serde(default)]
    pub variables: BTreeMap<String, String>,
    #[serde(default)]
    pub labels: Map<String, Value>,
}

/// One call as the host hands it.
#[derive(Deserialize)]
pub struct Handed {
    pub protocol: u32,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub entry: Option<String>,
    #[serde(default)]
    pub arguments: Option<Value>,
    pub session: Session,
}

/// What an entry answers: the lines a person reads, and the value a program reads beside them.
pub struct Answer {
    pub text: String,
    pub structured: Value,
}

impl Answer {
    /// `lines` a person reads, with `structured` the answer's own value beside them.
    pub fn reading(lines: impl IntoIterator<Item = String>, structured: Value) -> Self {
        let text = lines.into_iter().collect::<Vec<_>>().join("\n");
        Self {
            text: if text.is_empty() {
                "Nothing stands there.".to_owned()
            } else {
                text
            },
            structured,
        }
    }
}

/// An entry's JSON Schemas, written as its folder keeps them beside the manifest.
pub struct Schemas {
    pub input: String,
    pub output: Option<String>,
}

/// The schemas of the entry that takes `Ask` and answers `Answered`.
pub fn schemas_of<Ask: JsonSchema, Answered: JsonSchema>() -> Schemas {
    Schemas {
        input: written_schema(schemars::schema_for!(Ask)),
        output: Some(written_schema(schemars::schema_for!(Answered))),
    }
}

/// The schema of the entry that takes `Ask` and answers lines alone, holding no object.
pub fn input_schema_of<Ask: JsonSchema>() -> Schemas {
    Schemas {
        input: written_schema(schemars::schema_for!(Ask)),
        output: None,
    }
}

// A schema as its file keeps it.
fn written_schema<S: serde::Serialize>(schema: S) -> String {
    let mut text = serde_json::to_string_pretty(&schema).unwrap_or_default();
    text.push('\n');
    text
}

/// One entry of a tool, registered beside its answer.
pub trait Entry<C>: Send + Sync + 'static {
    /// The entry's name as its manifest declares it, without the namespace.
    const NAME: &'static str;

    /// Its schemas, as its folder keeps them beside the manifest.
    fn schemas(&self) -> Schemas;

    /// What the entry answers, or the English sentence saying why it refused.
    fn answer(&self, call: C) -> impl Future<Output = Result<Answer, String>> + Send;
}

type Answering<'a> = Pin<Box<dyn Future<Output = Result<Answer, String>> + Send + 'a>>;

/// An entry as the dispatcher holds it, whatever its type.
pub trait Held<C>: Send + Sync {
    fn name(&self) -> &'static str;
    fn schemas(&self) -> Schemas;
    fn answer(&self, call: C) -> Answering<'_>;
}

impl<C: 'static, E: Entry<C>> Held<C> for E {
    fn name(&self) -> &'static str {
        E::NAME
    }

    fn schemas(&self) -> Schemas {
        E::schemas(self)
    }

    fn answer(&self, call: C) -> Answering<'_> {
        Box::pin(E::answer(self, call))
    }
}

/// An entry's full name, as the host and the manifest write it.
pub fn full_name(namespace: &str, name: &str) -> String {
    format!("{namespace}/{name}")
}

/// The entry of `entries` the host called `full` for, none where it names another.
pub fn held<'a, C: 'a>(
    entries: impl IntoIterator<Item = &'a dyn Held<C>>,
    namespace: &str,
    full: &str,
) -> Option<&'a dyn Held<C>> {
    entries
        .into_iter()
        .find(|entry| full_name(namespace, entry.name()) == full)
}

/// What is wrong with the entries linked in: one full name held twice would leave which answers to the order
/// they were linked.
pub fn entry_faults<'a, C: 'a>(
    entries: impl IntoIterator<Item = &'a dyn Held<C>>,
    namespace: &str,
) -> Vec<String> {
    let mut seen = BTreeSet::new();
    entries
        .into_iter()
        .map(|entry| full_name(namespace, entry.name()))
        .filter(|name| !seen.insert(name.clone()))
        .map(|name| format!("{name}: registered twice"))
        .collect()
}

/// A tool result a caller reads as a refusal.
pub fn refusal(why: &str) -> Value {
    json!({ "content": [{ "type": "text", "text": why }], "isError": true })
}

/// A call the program could not read an answer out of, which is not the caller's to fix.
pub fn failure(why: &str) -> Value {
    refusal(&format!("ERROR: {why}"))
}

/// The call the text hands, or the result that ends it.
pub fn handed(input: &str) -> Result<Handed, Value> {
    let handed: Handed = serde_json::from_str(input)
        .map_err(|why| failure(&format!("the call does not read: {why}")))?;
    if handed.protocol != PROTOCOL || handed.kind != "call" {
        return Err(failure(&format!(
            "this tool answers a protocol {PROTOCOL} call of one of its own entries alone"
        )));
    }
    Ok(handed)
}

/// An entry's answer, or its refusal, as the host takes it.
pub fn result(answered: Result<Answer, String>) -> Value {
    match answered {
        Ok(answer) => json!({
            "content": [{ "type": "text", "text": answer.text }],
            "isError": false,
            "structuredContent": answer.structured,
        }),
        Err(why) => refusal(&why),
    }
}
