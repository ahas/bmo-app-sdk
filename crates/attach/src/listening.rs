//! The attachment stated for a listener, at the address a peer reaches it.

use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use bmo_app_manifest::Offer;

use crate::{Account, Fault};

/// The address a listener states: one listening on every address is reached on the loopback.
pub fn address_of(mut listening: SocketAddr) -> String {
    if listening.ip().is_unspecified() {
        listening.set_ip(Ipv4Addr::LOCALHOST.into());
    }
    format!("http://{listening}")
}

impl Account {
    /// States the attachment of a unit listening at `listening`, as [`Account::announce_when_answered`] does.
    pub async fn announce_listening(
        &self,
        listening: SocketAddr,
        offer: &Offer,
        pause: Duration,
    ) -> Result<(), Fault> {
        self.announce_when_answered(&address_of(listening), offer, pause)
            .await
    }
}
