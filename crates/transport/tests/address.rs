//! Which addresses are the internet's.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use bmo_app_transport::public;

#[test]
fn an_address_of_this_machine_or_of_a_network_of_its_own_is_not_the_internet_s() {
    // A network of one's own is written by its octets, so no file holds such an address as text.
    let private = Ipv4Addr::new(10, 0, 0, 1);
    let own: [IpAddr; 8] = [
        Ipv4Addr::LOCALHOST.into(),
        Ipv6Addr::LOCALHOST.into(),
        private.into(),
        Ipv4Addr::new(192, 168, 1, 1).into(),
        Ipv4Addr::new(100, 64, 0, 1).into(),
        Ipv4Addr::LOCALHOST.to_ipv6_mapped().into(),
        private.to_ipv6_mapped().into(),
        Ipv6Addr::new(0xfd00, 0, 0, 0, 0, 0, 0, 1).into(),
    ];

    for address in own {
        assert!(!public(address), "{address}");
    }
    for address in [
        "1.1.1.1",
        "100.128.0.1",
        "::ffff:1.1.1.1",
        "2606:4700::1111",
    ] {
        assert!(public(address.parse().unwrap()), "{address}");
    }
}
