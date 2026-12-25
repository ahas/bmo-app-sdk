//! A tool program apart from its service, each entry one call of a route.

use std::collections::BTreeMap;
use std::future::Future;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use reqwest::{Method, Url};
use serde::de::{DeserializeOwned, IgnoredAny};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::{DATA_ROOT_VARIABLE, PROTOCOL};

/// The key file under the data root the tool host's processes present: one key for every agency process.
pub const IDENTITY_FILE: &str = "env/identity/agency.token";

/// One session's record, as much of it as a route tool reads. `L` is what a tool reads of the labels.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Session<L = IgnoredAny> {
    #[serde(default)]
    pub holder_name: String,
    #[serde(default)]
    pub variables: BTreeMap<String, String>,
    #[serde(default)]
    pub labels: L,
}

/// One call handed by the host.
#[derive(Clone, Debug, Deserialize)]
#[serde(bound(deserialize = "L: Default + Deserialize<'de>"))]
pub struct Handed<L = IgnoredAny> {
    pub protocol: u32,
    #[serde(default)]
    pub entry: String,
    #[serde(default)]
    pub arguments: Value,
    #[serde(default)]
    pub session: Session<L>,
}

/// The host's tool result.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Answer {
    pub content: Vec<Value>,
    #[serde(rename = "isError")]
    pub is_error: bool,
    #[serde(rename = "structuredContent", skip_serializing_if = "Option::is_none")]
    pub structured: Option<Value>,
}

impl Answer {
    /// The service's answer, as text a person reads and as the value a program reads.
    pub fn reading(value: Value) -> Self {
        let text = if value.is_null() {
            "Done.".to_owned()
        } else {
            serde_json::to_string_pretty(&value).unwrap_or_default()
        };
        Self {
            content: vec![json!({ "type": "text", "text": text })],
            is_error: false,
            structured: (!value.is_null()).then_some(value),
        }
    }

    /// A failure saying why in English.
    pub fn refusal(why: impl Into<String>) -> Self {
        Self {
            content: vec![json!({ "type": "text", "text": why.into() })],
            is_error: true,
            structured: None,
        }
    }

    /// The text the answer carries.
    pub fn text(&self) -> String {
        self.content
            .iter()
            .filter_map(|piece| piece["text"].as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// What names one service to its tool.
#[derive(Clone, Copy, Debug)]
pub struct Unit {
    /// The word the sentences call the service by, as in `the <name> service`.
    pub name: &'static str,
    /// The env file under the data root.
    pub env_file: &'static str,
    pub address_variable: &'static str,
    pub token_variable: &'static str,
}

/// A service as its tool reaches it.
#[derive(Clone, PartialEq, Eq)]
pub struct Service {
    /// The word the sentences call the service by.
    pub name: &'static str,
    pub url: String,
    /// The agency identity key where the deployment made one, else the service token of the env file.
    pub bearer: String,
    /// The service token where the bearer is the key: presented once more where the service refuses the key.
    pub old_token: Option<String>,
}

// The bearer and the old token are secrets, so they are never printed.
impl std::fmt::Debug for Service {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Service")
            .field("name", &self.name)
            .field("url", &self.url)
            .finish_non_exhaustive()
    }
}

/// The data root the tool's record hands in as `BMO_DATA_DIR`; a record that hands none is a failure naming it.
pub fn data_root<L>(session: &Session<L>) -> Result<PathBuf, String> {
    session
        .variables
        .get(DATA_ROOT_VARIABLE)
        .map(PathBuf::from)
        .ok_or_else(|| {
            format!(
                "no data root: the tool's record names no {DATA_ROOT_VARIABLE}, the data root the tool host hands in"
            )
        })
}

/// An env file's `KEY=value` lines; a file that does not stand holds none, one that cannot be read is why.
pub fn env_file(path: &Path) -> Result<BTreeMap<String, String>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(key, value)| (key.trim().to_owned(), value.trim().to_owned()))
            .collect()),
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(why) => Err(format!("{} cannot be read: {why}", path.display())),
    }
}

/// The key the file holds; none where the file does not stand, and a failure naming it where it is empty or
/// cannot be read.
pub fn identity_key(path: &Path) -> Result<Option<String>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) if text.trim().is_empty() => Err(format!("{} is empty", path.display())),
        Ok(text) => Ok(Some(text.trim().to_owned())),
        Err(why) if why.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(why) => Err(format!("{} cannot be read: {why}", path.display())),
    }
}

/// The service of `unit` as the session's data root names it.
pub fn service<L>(session: &Session<L>, unit: &Unit) -> Result<Service, String> {
    let Unit {
        name,
        env_file: file_name,
        address_variable,
        token_variable,
    } = *unit;
    let root = data_root(session)?;
    let file = env_file(&root.join(file_name))?;
    let variable = |wanted: &str| {
        file.get(wanted)
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    };
    let key = identity_key(&root.join(IDENTITY_FILE))?;
    let url = variable(address_variable).ok_or_else(|| {
        format!("the {name} service's address is set nowhere: no {address_variable} in {file_name}")
    })?;
    let (bearer, old_token) = match (key, variable(token_variable)) {
        (Some(key), token) => {
            let old = token.filter(|old| *old != key);
            (key, old)
        }
        (None, Some(token)) => (token, None),
        (None, None) => {
            return Err(format!(
                "the {name} service's key or token is set nowhere: no {IDENTITY_FILE} and no {token_variable} in {file_name}"
            ));
        }
    };
    Ok(Service {
        name,
        url: url.trim_end_matches('/').to_owned(),
        bearer,
        old_token,
    })
}

/// The last part of a full name, `<namespace>/<name>`.
pub fn entry_name(entry: &str) -> &str {
    entry.rsplit('/').next().unwrap_or(entry)
}

/// The holder the call acts for.
pub fn holder<L>(session: &Session<L>) -> Result<&str, String> {
    Some(session.holder_name.trim())
        .filter(|holder| !holder.is_empty())
        .ok_or_else(|| "the session names no holder, so no person is acted for".to_owned())
}

/// The call's arguments, those that are null left out.
pub fn arguments(handed: &Value) -> Result<Map<String, Value>, String> {
    let mut arguments = match handed {
        Value::Object(arguments) => arguments.clone(),
        Value::Null => Map::new(),
        _ => return Err("the arguments are no object".to_owned()),
    };
    arguments.retain(|_, value| !value.is_null());
    Ok(arguments)
}

// One argument of a path, taken out of the arguments.
fn taken(name: &str, arguments: &mut Map<String, Value>) -> Result<String, String> {
    match arguments.remove(name) {
        Some(Value::String(text)) if !text.is_empty() => Ok(text),
        Some(Value::Number(number)) => Ok(number.to_string()),
        _ => Err(format!("`{name}` is required")),
    }
}

/// A path's `{names}` filled from the arguments as they stand, each taken out of them.
pub fn filled(path: &str, arguments: &mut Map<String, Value>) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = path;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let close = rest[open..]
            .find('}')
            .map(|at| open + at)
            .ok_or("a path is not closed")?;
        out.push_str(&taken(&rest[open + 1..close], arguments)?);
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// A path's segments, each `{name}` filled from the arguments and taken out of them, one whole segment whatever
/// it holds.
pub fn filled_segments(
    path: &str,
    arguments: &mut Map<String, Value>,
) -> Result<Vec<String>, String> {
    path.split('/')
        .filter(|segment| !segment.is_empty())
        .map(|segment| {
            match segment
                .strip_prefix('{')
                .and_then(|rest| rest.strip_suffix('}'))
            {
                Some(name) => taken(name, arguments),
                None => Ok(segment.to_owned()),
            }
        })
        .collect()
}

/// An argument as a query carries it; none for one a query cannot.
pub fn query_value(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

impl Service {
    /// The service's address with `segments` appended, each percent-encoded as one path segment.
    pub fn route_url(&self, segments: &[String]) -> Result<Url, String> {
        let name = self.name;
        let mut url = Url::parse(&self.url)
            .map_err(|why| format!("the {name} service's address does not read: {why}"))?;
        url.path_segments_mut()
            .map_err(|()| format!("the {name} service's address takes no path"))?
            .pop_if_empty()
            .extend(segments);
        Ok(url)
    }

    /// One call of the route at `url`: its answer as JSON, or the service's refusal in words.
    pub async fn call(
        &self,
        holder: &str,
        method: &str,
        url: &str,
        arguments: Map<String, Value>,
    ) -> Result<Value, String> {
        let name = self.name;
        let method = Method::from_bytes(method.as_bytes()).map_err(|why| why.to_string())?;
        // The road is the base's: the socket beside the service's port where one answers on this machine.
        let client = bmo_app_transport::apply(reqwest::Client::builder().no_proxy(), &self.url)
            .build()
            .map_err(|why| format!("no HTTP client: {why}"))?;
        let query: Vec<(String, String)> = if method == Method::GET {
            arguments
                .iter()
                .filter_map(|(key, value)| query_value(value).map(|value| (key.clone(), value)))
                .collect()
        } else {
            Vec::new()
        };
        let body = Value::Object(arguments);
        let send = |bearer: &str| {
            let request = client
                .request(method.clone(), url)
                .bearer_auth(bearer)
                .header("holder-name", holder);
            if method == Method::GET {
                request.query(&query).send()
            } else {
                request.json(&body).send()
            }
        };
        let unreached =
            |why: reqwest::Error| format!("the {name} service could not be reached: {why}");
        let mut response = send(&self.bearer).await.map_err(unreached)?;
        if let Some(old) = &self.old_token
            && matches!(response.status().as_u16(), 401 | 403)
        {
            response = send(old).await.map_err(unreached)?;
        }
        let status = response.status();
        let text = response
            .text()
            .await
            .map_err(|why| format!("the {name} service's answer could not be read: {why}"))?;
        if !status.is_success() {
            return Err(refused(&text));
        }
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text)
            .map_err(|why| format!("the {name} service's answer does not read: {why}"))
    }
}

// The service's refusal in words: its sentence, who may, the next step and its code.
fn refused(text: &str) -> String {
    let said: Value = serde_json::from_str(text).unwrap_or(Value::Null);
    let code = said["code"].as_str().unwrap_or("error");
    let mut words = said["error"].as_str().unwrap_or(text).to_owned();
    if let Some(who) = said["whoMay"].as_str() {
        words.push_str(&format!(" Who may: {who}."));
    }
    if let Some(next) = said["next"].as_str() {
        words.push_str(&format!(" Next: {next}"));
    }
    format!("{words} ({code})")
}

/// What the handed text comes to: `answer`'s answer, or the refusal of a call that does not read or speaks
/// another protocol.
pub async fn answered<L, F>(text: &str, answer: impl FnOnce(Handed<L>) -> F) -> Answer
where
    L: Default + DeserializeOwned,
    F: Future<Output = Answer>,
{
    match serde_json::from_str::<Handed<L>>(text) {
        Ok(handed) if handed.protocol != PROTOCOL => {
            Answer::refusal(format!("protocol {} is not spoken", handed.protocol))
        }
        Ok(handed) => answer(handed).await,
        Err(why) => Answer::refusal(format!("the call does not read: {why}")),
    }
}

/// The executable's whole run: the call read from standard input, answered on standard output.
pub async fn run<L, F>(answer: impl FnOnce(Handed<L>) -> F) -> ExitCode
where
    L: Default + DeserializeOwned,
    F: Future<Output = Answer>,
{
    let mut text = String::new();
    let answer = match std::io::stdin().lock().read_to_string(&mut text) {
        Ok(_) => answered(&text, answer).await,
        Err(why) => Answer::refusal(format!("the call could not be read: {why}")),
    };
    let text = serde_json::to_string(&answer).unwrap_or_default();
    match std::io::stdout().lock().write_all(text.as_bytes()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("the answer could not be written: {why}");
            ExitCode::FAILURE
        }
    }
}
