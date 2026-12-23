//! What a deployment step asks of the account service for a repository with no server of its own to ask it.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use bmo_app_attach::{Account, Slots};

/// The code `slot` ends with where nothing fills the slot.
pub const UNFILLED: u8 = 3;

/// How long a declaration is asked while the account service does not answer.
const WAIT: Duration = Duration::from_secs(120);
const PAUSE: Duration = Duration::from_secs(2);

/// The data root of this machine: `BMO_DATA_DIR`, else the deployment's own under the home folder.
fn data_root() -> Result<PathBuf, String> {
    if let Some(named) = std::env::var_os("BMO_DATA_DIR").filter(|named| !named.is_empty()) {
        return Ok(PathBuf::from(named));
    }
    let home = std::env::var_os("HOME").ok_or("neither BMO_DATA_DIR nor HOME is set")?;
    Ok(PathBuf::from(home).join(".local/share/bmo/data"))
}

/// The list of `file` declared under the key of `namespace`; a machine that names no account service declares
/// nothing.
async fn declare(data_root: &Path, namespace: &str, file: &Path) -> Result<(), String> {
    let text = std::fs::read_to_string(file)
        .map_err(|why| format!("{} is not read: {why}", file.display()))?;
    let relations = bmo_chain::read_designed(&text)?;
    let Some(account) = Account::of_machine(data_root, namespace)? else {
        println!("this machine names no account service: nothing is declared");
        return Ok(());
    };
    tokio::time::timeout(WAIT, account.declare_when_answered(&relations, PAUSE))
        .await
        .map_err(|_| "the account service did not answer".to_owned())?
        .map_err(|why| why.to_string())
}

/// The address of the first service by name that fills `slot`, asked under the key of `namespace`.
async fn address(data_root: &Path, namespace: &str, slot: &str) -> Result<Option<String>, String> {
    let Some(account) = Account::of_machine(data_root, namespace)? else {
        return Ok(None);
    };
    let filler = Slots::new(account)
        .first(slot)
        .await
        .map_err(|why| why.to_string())?;
    Ok(filler.map(|one| one.address))
}

fn run<T>(work: impl Future<Output = Result<T, String>>) -> Result<T, String> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|why| why.to_string())?
        .block_on(work)
}

fn failed(why: &str) -> ExitCode {
    eprintln!("bmo-app-declare: {why}");
    ExitCode::FAILURE
}

/// `bmo-app-declare relations <namespace>`.
pub fn answer_relations(namespace: &str, file: &Path) -> ExitCode {
    match data_root().and_then(|root| run(declare(&root, namespace, file))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => failed(&why),
    }
}

/// `bmo-app-declare slot <slot>`: prints the address, or ends with `UNFILLED` and prints nothing.
pub fn answer_slot(namespace: &str, slot: &str) -> ExitCode {
    match data_root().and_then(|root| run(address(&root, namespace, slot))) {
        Ok(Some(address)) => {
            println!("{address}");
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::from(UNFILLED),
        Err(why) => failed(&why),
    }
}
