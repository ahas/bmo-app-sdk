//! The road a call between units travels, as the repository's `docs/transport.md` states it: a
//! Unix socket within one machine, TCP between machines, and the unit's documented API unchanged
//! under either.
//!
//! A unit answers both roads. [`beside`] binds the socket standing beside the address the unit
//! bound, and the serving loop answers the same router on each; [`client`] and [`apply`] build a
//! client for one unit's address that takes that unit's socket where one answers beside the port
//! here and TCP everywhere else. Nothing here names a unit: the socket is named by the port it
//! stands beside, which both ends of a call already hold.
//!
//! The socket is a Unix platform's road. On a target whose platform has no Unix sockets nothing is
//! stood and nothing is taken: the unit answers the address it bound, every call of every client
//! travels TCP, and the machine's socket settings decide nothing.
//!
//! Beside the road stands `Ground`, the one opening of a path a caller names: a unit that reads or
//! writes a file of this machine for whoever calls hands the path and the caller's ground to it, and
//! a path outside that ground is refused in one sentence that tells nothing of the file. It rests on
//! a kernel that resolves a path beneath a held folder, so it stands on Linux alone.
//!
//! [`public`] answers whether an address is the internet's, for a unit that calls addresses others name.
//!
//! The machine decides the rest, through its own settings: `BMO_SOCKET_DIR` where the sockets
//! stand, `BMO_SOCKET_MODE` how far they are open, and `BMO_TRANSPORT=tcp` to pin a process to TCP.

use std::ffi::{OsStr, OsString};
use std::fmt::Display;
use std::path::{Path, PathBuf};

mod address;
mod client;
#[cfg(target_os = "linux")]
mod ground;
#[cfg(unix)]
mod stand;

#[cfg(feature = "serve")]
mod serving;

pub use address::public;
pub use client::{apply, client, path_for, socket_at, without_certificates};
#[cfg(target_os = "linux")]
pub use ground::Ground;
#[cfg(feature = "serve")]
pub use serving::{Serving, serving};
#[cfg(unix)]
pub use stand::{Bound, beside};

/// Whether this target's platform stands Unix sockets at all. Where it does not, there is no socket
/// road to stand or to take, and every call of every client travels the address it was given.
pub(crate) const SOCKET_ROAD: bool = cfg!(unix);

/// The folder a deployment's unit sockets stand in. Without it the machine's own runtime folder
/// under `bmo/` holds them, and without that `/tmp/bmo`.
const SOCKET_DIR: &str = "BMO_SOCKET_DIR";

/// The road a process is pinned to. `tcp` answers no socket and calls over TCP; anything else, and
/// nothing set, takes the socket beside a port where one answers here.
const TRANSPORT: &str = "BMO_TRANSPORT";

/// The folder a process' sockets stand in where it has neither the folder the deployment named nor
/// the machine's own runtime folder.
const FALLBACK_DIR: &str = "/tmp/bmo";

/// The folder of a deployment's sockets inside the machine's runtime folder.
const RUN_FOLDER: &str = "bmo";

/// The setting the machine's runtime folder stands in.
const RUNTIME_SETTING: &str = "XDG_RUNTIME_DIR";

/// Whether this process is pinned to TCP, answering no socket and taking none.
fn pinned_to_tcp() -> bool {
    setting(TRANSPORT).is_some_and(|road| road.eq_ignore_ascii_case("tcp"))
}

/// One of the machine's settings, where it stands and is not blank.
fn setting(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

/// The folder this process' sockets stand in, where it has a socket road and is not pinned to TCP:
/// the one the deployment named, else the machine's runtime folder under `bmo/`, else `/tmp/bmo`. A
/// named folder that is no absolute way to stand at is said and leaves the process with no socket at
/// all.
fn folder() -> Option<PathBuf> {
    if !SOCKET_ROAD || pinned_to_tcp() {
        return None;
    }
    if let Some(named) = setting(SOCKET_DIR) {
        let named = PathBuf::from(named);
        if named.is_absolute() {
            return Some(named);
        }
        said(format_args!(
            "{SOCKET_DIR} holds {}, which is no folder to stand a socket in",
            named.display()
        ));
        return None;
    }
    if let Some(runtime) = setting(RUNTIME_SETTING) {
        let runtime = PathBuf::from(runtime);
        if runtime.is_absolute() {
            return Some(runtime.join(RUN_FOLDER));
        }
    }
    Some(PathBuf::from(FALLBACK_DIR))
}

/// Where the socket beside a port stands, under a folder.
fn path_in(folder: &Path, port: u16) -> PathBuf {
    folder.join(format!("{port}.sock"))
}

/// The port of a call to this address, where the address names this machine's own loopback: the only
/// address a socket of this machine can stand beside. A host that is no address, and no `localhost`,
/// is not taken for this machine's own, whatever the machine's own names resolve it to.
fn loopback_port(url: &str) -> Option<u16> {
    let address = reqwest::Url::parse(url).ok()?;
    let host = address
        .host_str()?
        .trim_start_matches('[')
        .trim_end_matches(']');
    let own = match host.parse::<std::net::IpAddr>() {
        Ok(machine) => machine.is_loopback(),
        Err(_) => host.eq_ignore_ascii_case("localhost"),
    };
    own.then(|| address.port_or_known_default()).flatten()
}

/// Says one line of what the road did, on the standard error the service manager keeps. A base
/// names no consumer, so the line opens with what the process was started as.
pub(crate) fn said(line: impl Display) {
    let who = std::env::current_exe()
        .ok()
        .and_then(|started| started.file_name().map(OsStr::to_os_string))
        .and_then(|name| {
            Path::new(&name)
                .file_stem()
                .map(|started| started.to_os_string())
        })
        .unwrap_or_else(|| OsString::from("bmo-app-transport"));
    eprintln!("{}: {line}", who.to_string_lossy());
}
