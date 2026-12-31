use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use tokio::net::TcpSocket;

/// A port bound and never listened on until the test process ends: a connection to it is refused, no bind to
/// port 0 is given its number, and a bind with SO_REUSEADDR still opens it.
#[derive(Clone, Copy, Debug)]
pub struct HeldPort {
    host: IpAddr,
    pub number: u16,
}

impl HeldPort {
    pub fn take() -> Self {
        Self::take_at(Ipv4Addr::LOCALHOST)
    }

    pub fn take_at(host: impl Into<IpAddr>) -> Self {
        let host = host.into();
        let socket = match host {
            IpAddr::V4(_) => TcpSocket::new_v4(),
            IpAddr::V6(_) => TcpSocket::new_v6(),
        }
        .unwrap();

        socket.set_reuseaddr(true).unwrap();
        socket.bind(SocketAddr::new(host, 0)).unwrap();

        let number = socket.local_addr().unwrap().port();

        // Never closed, so a port taken for its number alone stays held.
        std::mem::forget(socket);

        Self { host, number }
    }

    pub fn address(&self) -> SocketAddr {
        SocketAddr::new(self.host, self.number)
    }

    pub fn url(&self) -> String {
        format!("http://{}", self.address())
    }
}
