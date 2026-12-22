//! The attachment a service states as it starts serving (`docs/service.md`, 「What attaches」), with no code of the
//! service's own: its unit names its manifest, and the serving loop does the rest.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::time::Duration;

use bmo_app_attach::Account;
use bmo_app_manifest::Manifest;
use tokio::net::TcpListener;
use tokio::task::JoinHandle;

/// The variable a generated service unit names the release's manifest in.
const MANIFEST_VARIABLE: &str = "BMO_ATTACH_MANIFEST";
/// How long after an unanswered attachment it is stated again.
const PAUSE: Duration = Duration::from_secs(5);

/// States the attachment of the manifest at `manifest` for a service listening at `listening`, asking again after
/// `pause` while the account service does not answer. A manifest with no `[attach]`, and a machine that names no
/// account service, state nothing.
pub async fn announce(
    manifest: &Path,
    data_root: &Path,
    listening: SocketAddr,
    pause: Duration,
) -> Result<(), String> {
    let text = std::fs::read_to_string(manifest)
        .map_err(|why| format!("{} is not read: {why}", manifest.display()))?;
    let manifest = Manifest::parse(&text)?;
    let Some(offer) = &manifest.attach else {
        return Ok(());
    };
    let Some(account) = Account::of_machine(data_root, manifest.namespace())? else {
        return Ok(());
    };
    account
        .announce_when_answered(&address(listening), offer, pause)
        .await
        .map_err(|why| why.to_string())
}

/// The announcement begun beside the serving, where the unit names a manifest; a failure is said once and the
/// service serves all the same.
pub(crate) fn start(listener: &TcpListener) -> Option<JoinHandle<()>> {
    let manifest = PathBuf::from(std::env::var_os(MANIFEST_VARIABLE)?);
    let listening = listener.local_addr().ok()?;
    let data_root = data_root()?;
    Some(tokio::spawn(async move {
        if let Err(why) = announce(&manifest, &data_root, listening, PAUSE).await {
            eprintln!("the attachment was not stated: {why}");
        }
    }))
}

// The machine's data root, where the account service's address and the unit's key stand.
fn data_root() -> Option<PathBuf> {
    std::env::var_os("BMO_DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share/bmo/data"))
        })
}

// The address a peer reaches the listener at: one listening on every address is reached on the loopback.
fn address(listening: SocketAddr) -> String {
    let ip = match listening.ip() {
        IpAddr::V4(ip) if ip.is_unspecified() => Ipv4Addr::LOCALHOST.into(),
        IpAddr::V6(ip) if ip.is_unspecified() => Ipv6Addr::LOCALHOST.into(),
        ip => ip,
    };
    format!("http://{}", SocketAddr::new(ip, listening.port()))
}
