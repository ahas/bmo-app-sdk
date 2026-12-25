//! The one request a placed executable is handed on standard input and the one object it answers on
//! standard output.

use std::fmt;
use std::future::Future;
use std::process::ExitCode;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// The protocol version spoken here.
pub const PROTOCOL: u32 = 1;

/// What a placed executable is asked.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Asked {
    /// One entry, by its full name, called with its arguments; answered with a tool result.
    Call {
        entry: String,
        #[serde(default)]
        arguments: Value,
        /// When the call was first asked, in epoch milliseconds: named only where the host takes an
        /// earlier call up again.
        #[serde(default)]
        first_asked_at: Option<u64>,
    },
    /// The resources it serves, answered `{"resources": [...]}`.
    ResourcesList,
    /// One resource, answered `{"contents": [...]}`, or `{"error": "<why>"}` where it cannot be read.
    ResourcesRead { uri: String },
    /// Any other kind: a claim, a helper's start, a server's start.
    #[serde(other)]
    Other,
}

/// What the executable is handed: the protocol version, what it is asked and the record it is asked under,
/// read as the caller's own type `S`. The sockets the host hands beside them are passed over.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Handed<S> {
    pub protocol: u32,
    #[serde(flatten)]
    pub asked: Asked,
    pub session: S,
}

/// Why what stood on standard input is not taken for a call. A program that words its own refusal matches
/// it; `Display` is the sentence for the others.
#[derive(Debug)]
pub enum Unread {
    /// It is no request.
    Request(serde_json::Error),
    /// It speaks this protocol, another than [`PROTOCOL`].
    Protocol(u32),
}

impl fmt::Display for Unread {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Request(why) => write!(f, "the request does not read: {why}"),
            Self::Protocol(spoken) => write!(
                f,
                "the request speaks protocol {spoken}, and this tool speaks {PROTOCOL}"
            ),
        }
    }
}

impl std::error::Error for Unread {}

/// The request read off `input`.
pub fn read_handed<S: DeserializeOwned>(input: impl std::io::Read) -> Result<Handed<S>, Unread> {
    let handed: Handed<S> = serde_json::from_reader(input).map_err(Unread::Request)?;

    if handed.protocol != PROTOCOL {
        return Err(Unread::Protocol(handed.protocol));
    }

    Ok(handed)
}

/// A placed executable's whole `main`: its request read off standard input, answered by `answer`, and the
/// answer written on standard output. A request that does not read, or one `answer` refuses, is said on
/// standard error and ends the executable unclean, which the host takes as a failed call.
pub async fn answer_standard_io<S, F, Answered>(answer: F) -> ExitCode
where
    S: DeserializeOwned,
    F: FnOnce(Handed<S>) -> Answered,
    Answered: Future<Output = Result<Value, String>>,
{
    let said = match read_handed(std::io::stdin().lock()) {
        Ok(handed) => answer(handed).await,
        Err(why) => Err(why.to_string()),
    };
    let written = said.and_then(|said| {
        serde_json::to_writer(std::io::stdout().lock(), &said)
            .map_err(|why| format!("the answer could not be written: {why}"))
    });

    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}
