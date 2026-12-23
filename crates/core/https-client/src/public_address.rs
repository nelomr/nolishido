// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Which IP addresses are public, from the IANA registries of special-purpose addresses: that of
//! IPv4 as updated on 2026-12-08 and that of IPv6 as updated on 2025-10-09, both read on 2026-12-23,
//! and RFC 5771 for multicast.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

#[cfg(test)]
mod tests;

/// The IPv4 blocks that are not public, each with its length and its name in the registry. The
/// registry marks two addresses of `192.0.0.0/24` as reachable, for protocols that are no web
/// server: the whole block is here.
const NOT_PUBLIC_IPV4: &[(Ipv4Addr, u32)] = &[
    (Ipv4Addr::UNSPECIFIED, 8),           // "This network"
    (Ipv4Addr::new(10, 0, 0, 0), 8),      // Private-Use
    (Ipv4Addr::new(100, 64, 0, 0), 10),   // Shared Address Space
    (Ipv4Addr::new(127, 0, 0, 0), 8),     // Loopback
    (Ipv4Addr::new(169, 254, 0, 0), 16),  // Link Local
    (Ipv4Addr::new(172, 16, 0, 0), 12),   // Private-Use
    (Ipv4Addr::new(192, 0, 0, 0), 24),    // IETF Protocol Assignments
    (Ipv4Addr::new(192, 0, 2, 0), 24),    // Documentation
    (Ipv4Addr::new(192, 88, 99, 0), 24),  // Deprecated (6to4 Relay Anycast)
    (Ipv4Addr::new(192, 168, 0, 0), 16),  // Private-Use
    (Ipv4Addr::new(198, 18, 0, 0), 15),   // Benchmarking
    (Ipv4Addr::new(198, 51, 100, 0), 24), // Documentation
    (Ipv4Addr::new(203, 0, 113, 0), 24),  // Documentation
    (Ipv4Addr::new(224, 0, 0, 0), 4),     // Multicast (RFC 5771)
    (Ipv4Addr::new(240, 0, 0, 0), 4),     // Reserved, with the limited broadcast
];

/// The IPv6 block that IANA assigns global unicast addresses from.
const GLOBAL_UNICAST: (Ipv6Addr, u32) = (Ipv6Addr::new(0x2000, 0, 0, 0, 0, 0, 0, 0), 3);

/// The blocks of [`GLOBAL_UNICAST`] that are not public, each with its length and what it is for.
const NOT_PUBLIC_IPV6: &[(Ipv6Addr, u32)] = &[
    (Ipv6Addr::new(0x2001, 0, 0, 0, 0, 0, 0, 0), 23), // IETF Protocol Assignments, with Teredo
    (Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 0), 32), // Documentation
    (Ipv6Addr::new(0x2002, 0, 0, 0, 0, 0, 0, 0), 16), // 6to4, which carries an IPv4 address
    (Ipv6Addr::new(0x3fff, 0, 0, 0, 0, 0, 0, 0), 20), // Documentation
];

/// The IPv6 block of NAT64 (RFC 6052), whose last 32 bits are an IPv4 address: a network with only
/// IPv6 gives these for every IPv4 server.
const NAT64: (Ipv6Addr, u32) = (Ipv6Addr::new(0x64, 0xff9b, 0, 0, 0, 0, 0, 0), 96);

/// Whether `address` is public. An IPv6 address that carries an IPv4 one is so only in the block of
/// NAT64, and when the one that it carries is.
pub(crate) fn is_public(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => is_public_ipv4(address),
        IpAddr::V6(address) => is_public_ipv6(address),
    }
}

fn is_public_ipv4(address: Ipv4Addr) -> bool {
    !NOT_PUBLIC_IPV4
        .iter()
        .any(|&block| is_inside(address, block))
}

fn is_public_ipv6(address: Ipv6Addr) -> bool {
    if is_inside(address, NAT64) {
        let [.., first, second, third, fourth] = address.octets();
        return is_public_ipv4(Ipv4Addr::new(first, second, third, fourth));
    }
    is_inside(address, GLOBAL_UNICAST)
        && !NOT_PUBLIC_IPV6
            .iter()
            .any(|&block| is_inside(address, block))
}

/// Whether the first `length` bits of `address` are those of `block`, of the same family.
fn is_inside<A: Into<IpAddr>>(address: A, (block, length): (A, u32)) -> bool {
    (bits_from_the_left(address.into()) ^ bits_from_the_left(block.into())).leading_zeros()
        >= length
}

/// The bits of `address`, with the first one of either family in the highest place.
fn bits_from_the_left(address: IpAddr) -> u128 {
    match address {
        IpAddr::V4(address) => u128::from(address.to_bits()) << 96,
        IpAddr::V6(address) => address.to_bits(),
    }
}
