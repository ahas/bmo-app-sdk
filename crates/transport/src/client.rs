//! Taking the road: a client for one unit's address, on the socket beside its port where one
//! answers here and on TCP everywhere else. On a target whose platform stands no Unix socket there
//! is no socket to take, and every address carries its own calls.

use std::path::{Path, PathBuf};

use std::net::IpAddr;

use reqwest::ClientBuilder;

use crate::{folder, loopback_port, path_in, public};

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
/// after them or not at all. On a target that stands no socket the builder is handed back as it
/// stands, and the address carries the calls.
pub fn apply(builder: ClientBuilder, url: &str) -> ClientBuilder {
    let builder = without_certificates(builder, url);
    match socket_at(url) {
        Some(socket) => over_socket(builder, socket),
        None => builder,
    }
}

/// Leaves the machine's certificates unread on a client whose address no certificate is asked for:
/// `http://` to `localhost` or to an address that is not the internet's. Every other address keeps
/// them.
pub fn without_certificates(builder: ClientBuilder, url: &str) -> ClientBuilder {
    if unencrypted_here(url) {
        builder.tls_certs_only([])
    } else {
        builder
    }
}

// A named host is not taken: a proxy in front of it may redirect to `https://`.
fn unencrypted_here(url: &str) -> bool {
    let Ok(address) = reqwest::Url::parse(url) else {
        return false;
    };
    let Some(host) = address.host_str() else {
        return false;
    };
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let near = match host.parse::<IpAddr>() {
        Ok(machine) => !public(machine),
        Err(_) => host.eq_ignore_ascii_case("localhost"),
    };
    address.scheme() == "http" && near
}

/// Sends a client's calls over the socket standing at this path.
#[cfg(unix)]
fn over_socket(builder: ClientBuilder, socket: PathBuf) -> ClientBuilder {
    builder.unix_socket(socket)
}

#[cfg(not(unix))]
fn over_socket(builder: ClientBuilder, _socket: PathBuf) -> ClientBuilder {
    builder
}

/// The socket a call to this address takes: where the address names this machine's own loopback port
/// and something answers beside that port here.
pub fn socket_at(url: &str) -> Option<PathBuf> {
    let socket = path_for(url)?;
    answering(&socket).then_some(socket)
}

/// Whether something answers on the socket standing at this path. Where the platform has no Unix
/// sockets, nothing stands anywhere.
#[cfg(unix)]
fn answering(socket: &Path) -> bool {
    std::os::unix::net::UnixStream::connect(socket).is_ok()
}

#[cfg(not(unix))]
fn answering(_socket: &Path) -> bool {
    false
}

/// Where the socket beside this address stands, whether or not anything answers on it. `None` for an
/// address of another machine, of no port this machine could hold a socket beside, on a process
/// pinned to TCP, and on a target whose platform has no Unix sockets.
pub fn path_for(url: &str) -> Option<PathBuf> {
    let port = loopback_port(url)?;
    Some(path_in(&folder()?, port))
}
