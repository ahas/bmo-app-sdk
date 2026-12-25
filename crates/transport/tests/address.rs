//! Which addresses are the internet's.

use bmo_app_transport::public;

#[test]
fn an_address_of_this_machine_or_of_a_network_of_its_own_is_not_the_internet_s() {
    for address in [
        "127.0.0.1",
        "::1",
        "10.0.0.1",
        "192.168.1.1",
        "100.64.0.1",
        "::ffff:127.0.0.1",
        "::ffff:10.0.0.1",
        "fd00::1",
    ] {
        assert!(!public(address.parse().unwrap()), "{address}");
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
