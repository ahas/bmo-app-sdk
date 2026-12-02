//! Standing a unit's socket up beside the address it answers, and taking it away again. This is the
//! socket road of a Unix platform: a target whose platform has no Unix sockets builds none of it,
//! and every unit there answers the address it bound over TCP alone (`docs/transport.md`).

use std::fs;
use std::io;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};

use tokio::net::{TcpListener, UnixListener};

use crate::{folder, path_in, said, setting};

/// The octal mode of a unit's socket file, `0600` unless a deployment widens it for units that run
/// under several users sharing a group.
const SOCKET_MODE: &str = "BMO_SOCKET_MODE";

/// The mode a socket stands in unless the deployment says otherwise: the same reach the machine's
/// other control sockets have, one user.
const DEFAULT_MODE: u32 = 0o600;

/// The mode of a socket folder this process made itself: entered by its own user alone.
const FOLDER_MODE: u32 = 0o700;

/// The mode a socket file stands in, read from the machine's setting as an octal number. A value
/// that is no octal mode is said, and the default kept.
fn mode() -> u32 {
    let Some(said_mode) = setting(SOCKET_MODE) else {
        return DEFAULT_MODE;
    };
    match u32::from_str_radix(&said_mode, 8) {
        Ok(wide) => wide,
        Err(_) => {
            said(format_args!(
                "{SOCKET_MODE} holds {said_mode}, which is no octal mode; the socket stands {DEFAULT_MODE:#o}"
            ));
            DEFAULT_MODE
        }
    }
}

/// A socket a unit stands: the listener to answer a router on, and the path it is bound at. Split it
/// with [`Bound::into_parts`] to answer on it: the path then belongs to the [`Standing`] that comes
/// back with the listener, and goes when the road that answered on it ends.
pub struct Bound {
    listener: UnixListener,
    path: PathBuf,
}

impl Bound {
    /// The socket, split into the listener to serve and the standing of its path.
    #[must_use]
    pub fn into_parts(self) -> (UnixListener, Standing) {
        (self.listener, Standing { path: self.path })
    }

    /// Where the socket stands.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// The standing of a unit's socket path. While it is held the path is this unit's, and when it is
/// dropped the path is taken away, so a caller never finds a dead socket under a name and a
/// replacement finds no body's socket under its own.
pub struct Standing {
    path: PathBuf,
}

impl Standing {
    /// Where the socket stands, and stood while this was held.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for Standing {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// The sockets standing beside the address a unit bound: its port's socket, where a socket folder
/// is reachable to this process and the path is free or only what a body that died left there, and
/// nothing where the machine is pinned to TCP, no folder is reachable, or another body still
/// answers on the path. Each of those facts is said once, and none of them keeps a service from
/// standing on the address it bound.
pub fn beside(listener: &TcpListener) -> Vec<Bound> {
    let address = match listener.local_addr() {
        Ok(address) => address,
        Err(why) => {
            said(format_args!(
                "the address bound could not be read, so no socket stands beside it: {why}"
            ));
            return Vec::new();
        }
    };
    let Some(folder) = folder() else {
        return Vec::new();
    };
    let path = path_in(&folder, address.port());
    match stand(&folder, &path, mode()) {
        Ok(listener) => {
            said(format_args!(
                "the socket of {address} stands at {}",
                path.display()
            ));
            Vec::from([Bound { listener, path }])
        }
        Err(why) if why.kind() == io::ErrorKind::AlreadyExists => {
            said(format_args!(
                "another body answers on {}, so this one keeps the address alone",
                path.display()
            ));
            Vec::new()
        }
        Err(why) => {
            said(format_args!(
                "no socket could stand at {}, so this one keeps the address alone: {why}",
                path.display()
            ));
            Vec::new()
        }
    }
}

/// Binds the socket at `path`, after clearing what a body that died left there.
fn stand(folder: &Path, path: &Path, standing_mode: u32) -> io::Result<UnixListener> {
    ready(folder)?;
    clear(path)?;
    let standing = std::os::unix::net::UnixListener::bind(path)?;
    // The mode is set after the bind, so the folder's own permission is what bounds the short
    // moment before it: a folder this call made belongs to this user alone.
    fs::set_permissions(path, fs::Permissions::from_mode(standing_mode))?;
    standing.set_nonblocking(true)?;
    UnixListener::from_std(standing)
}

/// Makes sure the folder stands, and belongs to this process alone where this is the one that made
/// it. A folder that already stood is left as its own owner set it.
fn ready(folder: &Path) -> io::Result<()> {
    let stood = folder.exists();
    fs::create_dir_all(folder)?;
    if !stood {
        fs::set_permissions(folder, fs::Permissions::from_mode(FOLDER_MODE))?;
    }
    Ok(())
}

/// Takes away what stands at the path and answers nothing, and refuses a path another body is
/// answered on, or one this process cannot tell.
fn clear(path: &Path) -> io::Result<()> {
    let standing = match fs::symlink_metadata(path) {
        Ok(standing) => standing,
        Err(why) if why.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(why) => return Err(why),
    };
    let kind = standing.file_type();
    if kind.is_symlink() {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "a link stands at the path",
        ));
    }
    if !kind.is_socket() {
        // No socket can be answered on, so whatever stands here is what an earlier body left.
        return fs::remove_file(path);
    }
    match UnixStream::connect(path) {
        Ok(_) => Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "a body answers on the path",
        )),
        Err(why)
            if matches!(
                why.kind(),
                io::ErrorKind::ConnectionRefused | io::ErrorKind::NotFound
            ) =>
        {
            fs::remove_file(path)
        }
        Err(why) => Err(why),
    }
}
