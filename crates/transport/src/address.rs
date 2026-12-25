//! Which addresses are the internet's.

use std::net::IpAddr;

/// Whether an address is one of the internet's: none of this machine's loopback, a private, link-local,
/// shared or unspecified network, nor a multicast or broadcast address.
pub fn public(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(v4) => {
            let [first, second, ..] = v4.octets();

            !(v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_multicast()
                || v4.is_documentation()
                || first == 0
                || (first == 100 && (64..128).contains(&second)))
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return public(IpAddr::V4(v4));
            }

            let head = v6.segments()[0];

            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (head & 0xfe00) == 0xfc00
                || (head & 0xffc0) == 0xfe80)
        }
    }
}
