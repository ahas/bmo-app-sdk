//! Taking the road: a client for one unit's address, on the socket beside its port where one
//! answers here and on TCP everywhere else.

use std::os::unix::net::UnixStream;
use std::path::PathBuf;

use reqwest::ClientBuilder;

use crate::{folder, loopback_port, path_in};

/// A client for calls to one unit's documented address. Where that address names this machine's own
/// loopback port and a socket answers beside it here, every call of the client travels the socket;
/// every other address travels TCP. The URL, its scheme, its host and its port are sent as they
/// stand, so the unit answered cannot tell which road a call came by.
///
/// A client is cheap and is built where the address is known. A caller that stands before the unit
/// it calls takes TCP and keeps it until its client is built again.
pub fn client(url: &str) -> reqwest::Result<reqwest::Client> {
    apply(ClientBuilder::new(), url).build()
}

/// Sets the road on a client under build, leaving every other option of it as it was. The socket
/// road carries no TCP or proxy option, so a builder that pins one of those is handed to this call
/// after them or not at all.
pub fn apply(builder: ClientBuilder, url: &str) -> ClientBuilder {
    match socket_at(url) {
        Some(socket) => builder.unix_socket(socket),
        None => builder,
    }
}

/// The socket a call to this address takes: where the address names this machine's own loopback port
/// and something answers beside that port here.
pub fn socket_at(url: &str) -> Option<PathBuf> {
    let socket = path_for(url)?;
    UnixStream::connect(&socket).is_ok().then_some(socket)
}

/// Where the socket beside this address stands, whether or not anything answers on it. `None` for an
/// address of another machine, of no port this machine could hold a socket beside, or on a process
/// pinned to TCP.
pub fn path_for(url: &str) -> Option<PathBuf> {
    let port = loopback_port(url)?;
    Some(path_in(&folder()?, port))
}
