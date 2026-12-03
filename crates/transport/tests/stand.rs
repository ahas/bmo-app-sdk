//! Where a unit's socket stands beside its address, who is opened the way to it, and what is made of
//! a path another body holds. Every test here stands a socket, so none of them runs on a target
//! whose platform has none.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{FileTypeExt, PermissionsExt};
use std::os::unix::net::UnixListener as StandaloneListener;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};

use bmo_app_transport::{beside, path_for};

/// A port of this machine's own, held, with nothing standing at the socket path its name would give.
/// The socket folder knows a unit by its port alone, and a run that died leaves a path under a number
/// the machine hands out again, so a test's own premise cannot be laid before that path is taken up:
/// a path nothing answers on is cleared, as a unit clears one before it binds, and a path a live body
/// answers on is that body's, so another port is held instead. A port is asked a few times over before
/// the test says the machine has no port of its own to stand a socket beside.
async fn own_address() -> (tokio::net::TcpListener, u16) {
    for _ in 0..20 {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let path = standing_at(port);
        if UnixStream::connect(&path).is_ok() {
            drop(listener);
            continue;
        }
        let _ = fs::remove_file(&path);
        return (listener, port);
    }
    panic!("no port of this machine's own stands free of a socket path");
}

/// Where the socket of a held port would stand.
fn standing_at(port: u16) -> PathBuf {
    path_for(&format!("http://127.0.0.1:{port}/"))
        .expect("a port of this machine's own has a socket")
}

/// Binds a socket at a path outside this crate, as another body's would stand. The premise of these
/// tests is a path they make themselves: the port's own path was found free when the port was held.
fn held_by(path: &Path) -> StandaloneListener {
    StandaloneListener::bind(path).expect("another body may bind its own socket")
}

#[tokio::test]
async fn one_socket_stands_beside_the_address_and_reaches_its_user_alone() {
    let (address, port) = own_address().await;
    let sockets = beside(&address);

    assert_eq!(sockets.len(), 1, "the port has its one socket");
    let standing = &sockets[0];
    assert_eq!(
        standing.path(),
        &standing_at(port),
        "named by the port it stands beside"
    );
    assert!(
        UnixStream::connect(standing.path()).is_ok(),
        "something answers on the path the unit stands at"
    );
    let opened = fs::metadata(standing.path()).unwrap().permissions().mode();
    assert_eq!(
        opened & 0o777,
        0o600,
        "the socket is opened to its user alone"
    );
}

#[tokio::test]
async fn a_file_left_where_a_socket_stands_is_taken_away() {
    let (address, port) = own_address().await;
    let path = standing_at(port);
    fs::write(&path, "what a body left").unwrap();

    let sockets = beside(&address);

    assert_eq!(
        sockets.len(),
        1,
        "a file that answers nothing is no reason to keep the address alone"
    );
    assert!(
        fs::symlink_metadata(&path).unwrap().file_type().is_socket(),
        "what stands at the path now is a socket"
    );
}

#[tokio::test]
async fn a_socket_left_by_a_body_that_died_is_taken_away() {
    let (address, port) = own_address().await;
    let path = standing_at(port);
    drop(held_by(&path));
    assert!(
        path.exists(),
        "the dead path stands on until a unit clears it"
    );

    let sockets = beside(&address);

    assert_eq!(
        sockets.len(),
        1,
        "a path nothing answers on is cleared and bound again"
    );
    assert!(
        UnixStream::connect(&path).is_ok(),
        "the new unit answers on it"
    );
}

#[tokio::test]
async fn a_path_another_body_answers_on_is_left_to_that_body() {
    let (address, port) = own_address().await;
    let path = standing_at(port);
    let other = held_by(&path);

    let sockets = beside(&address);

    assert!(
        sockets.is_empty(),
        "a live socket of another body is never taken"
    );
    assert!(path.exists(), "its path stands where that body left it");
    drop(other);
    // The socket folder is the machine's own and stands open to every later run, so the body that
    // answered here goes with the test that made it: a dead path left under an ephemeral port's name
    // is a socket another run's test then finds standing.
    let _ = fs::remove_file(&path);
}

#[tokio::test]
async fn the_path_is_taken_away_when_the_road_ends() {
    let (address, _port) = own_address().await;
    let sockets = beside(&address);
    let held = sockets
        .into_iter()
        .next()
        .expect("the socket beside the port");
    let path = held.path().to_path_buf();
    // The road ends the way the serving loop ends it: the standing is given up once the road it
    // stands for ends, and takes the path with it.
    let (_listener, standing) = held.into_parts();

    drop(standing);

    assert!(
        !path.exists(),
        "a unit that stops leaves no dead socket under its name"
    );
}

#[tokio::test]
async fn only_an_address_of_this_machine_has_a_socket_here() {
    let local = path_for("http://127.0.0.1:7841/items").expect("this machine's own port");
    assert_eq!(
        local.file_name().unwrap(),
        "7841.sock",
        "named by the port alone"
    );
    assert_eq!(
        path_for("http://localhost:7841/items"),
        Some(local.clone()),
        "the name of this machine is its own address"
    );
    assert_eq!(
        path_for("http://[::1]:7841/items"),
        Some(local),
        "the other loopback of the same port is the same socket"
    );
    assert_eq!(
        path_for("http://127.0.0.1/").unwrap().file_name().unwrap(),
        "80.sock",
        "an address naming no port still has one to stand beside"
    );
    assert_eq!(
        path_for("https://another.machine/api"),
        None,
        "another machine's address has no socket here"
    );
    assert_eq!(path_for("bmo-agency"), None, "no address names no socket");
}
