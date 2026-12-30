use std::io::ErrorKind;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::Duration;

use bmo_app_testing::HeldPort;
use tokio::net::{TcpListener, TcpSocket, TcpStream};
use tokio::time::timeout;

async fn refused(address: SocketAddr) {
    let connected = timeout(Duration::from_secs(10), TcpStream::connect(address))
        .await
        .expect("an answer in time");

    assert_eq!(connected.unwrap_err().kind(), ErrorKind::ConnectionRefused);
}

#[tokio::test]
async fn a_held_port_refuses_keeps_its_number_and_can_be_opened() {
    for host in [
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        IpAddr::V6(Ipv6Addr::LOCALHOST),
    ] {
        let address = HeldPort::take_at(host).address();

        refused(address).await;

        let other = if address.is_ipv4() {
            TcpSocket::new_v4()
        } else {
            TcpSocket::new_v6()
        }
        .unwrap();

        assert_eq!(
            other.bind(address).unwrap_err().kind(),
            ErrorKind::AddrInUse
        );

        let listener = TcpListener::bind(address).await.unwrap();
        let (connected, accepted) = tokio::join!(TcpStream::connect(address), listener.accept());

        drop((connected.unwrap(), accepted.unwrap(), listener));
        refused(address).await;
    }
}
