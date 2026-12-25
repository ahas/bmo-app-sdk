//! What a running call asks, one JSON object a line, of its call-back socket and its shared helpers.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What a tool asks on its call-back socket, answered the same way.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CallBack {
    /// An entry called under the same record, by its full name; answered with its tool result.
    Call {
        entry: String,
        #[serde(default)]
        arguments: Value,
    },
    /// Which entry the record holds claims this address, answered `{"entry": …, "arguments": …}` or
    /// `{"entry": null}`.
    Claim { address: String },
}

/// The sockets a call was handed: its call-back socket into the host and each shared helper's, by the
/// helper's name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sockets {
    pub callback: Option<PathBuf>,
    pub shared: BTreeMap<String, PathBuf>,
}

impl Sockets {
    /// One thing asked on the call's call-back socket, answered as the host answers it.
    #[cfg(unix)]
    pub async fn call_back(&self, asked: &CallBack) -> Result<Value, String> {
        let socket = self
            .callback
            .as_deref()
            .ok_or("this call was handed no call-back socket")?;

        ask_line(socket, asked).await
    }

    /// The socket of the shared helper of this name.
    pub fn helper(&self, name: &str) -> Result<&Path, String> {
        self.shared
            .get(name)
            .map(PathBuf::as_path)
            .ok_or_else(|| format!("this call was handed no socket of the shared helper `{name}`"))
    }
}

/// One JSON object asked on one line of a socket, and the one line it is answered with read as `R`.
#[cfg(unix)]
pub async fn ask_line<R: serde::de::DeserializeOwned>(
    socket: &Path,
    asked: &impl Serialize,
) -> Result<R, String> {
    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

    let at = socket.display();
    let stream = tokio::net::UnixStream::connect(socket)
        .await
        .map_err(|why| format!("{at} could not be reached: {why}"))?;
    let (reading, mut writing) = stream.into_split();
    let mut line = serde_json::to_string(asked)
        .map_err(|why| format!("what was asked could not be written: {why}"))?;

    line.push('\n');
    writing
        .write_all(line.as_bytes())
        .await
        .map_err(|why| format!("{at} could not be asked: {why}"))?;

    let mut answer = String::new();

    BufReader::new(reading)
        .read_line(&mut answer)
        .await
        .map_err(|why| format!("{at} could not be read: {why}"))?;

    if answer.trim().is_empty() {
        return Err(format!("{at} answered nothing"));
    }

    serde_json::from_str(&answer).map_err(|why| format!("the answer of {at} does not read: {why}"))
}
