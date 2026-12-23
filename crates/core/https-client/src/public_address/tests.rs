// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Addresses that are not public": the edges of each block, and the forms of IPv6 that
//! carry an IPv4 address. Every address is written by hand, never worked out from its block.

use super::is_public;

/// A block, or what an address is, with the addresses to judge.
type Judged = (&'static str, &'static [&'static str]);

/// The first and the last address of each IPv4 block.
const INSIDE_IPV4_BLOCKS: &[Judged] = &[
    ("0.0.0.0/8", &["0.0.0.0", "0.255.255.255"]),
    ("10.0.0.0/8", &["10.0.0.0", "10.255.255.255"]),
    ("100.64.0.0/10", &["100.64.0.0", "100.127.255.255"]),
    ("127.0.0.0/8", &["127.0.0.0", "127.255.255.255"]),
    ("169.254.0.0/16", &["169.254.0.0", "169.254.255.255"]),
    ("172.16.0.0/12", &["172.16.0.0", "172.31.255.255"]),
    ("192.0.0.0/24", &["192.0.0.0", "192.0.0.255"]),
    ("192.0.2.0/24", &["192.0.2.0", "192.0.2.255"]),
    ("192.88.99.0/24", &["192.88.99.0", "192.88.99.255"]),
    ("192.168.0.0/16", &["192.168.0.0", "192.168.255.255"]),
    ("198.18.0.0/15", &["198.18.0.0", "198.19.255.255"]),
    ("198.51.100.0/24", &["198.51.100.0", "198.51.100.255"]),
    ("203.0.113.0/24", &["203.0.113.0", "203.0.113.255"]),
    ("224.0.0.0/4", &["224.0.0.0", "239.255.255.255"]),
    ("240.0.0.0/4", &["240.0.0.0", "255.255.255.255"]),
];

/// The nearest address on each side of each IPv4 block that no other block has. Nothing is below
/// `0.0.0.0/8`, and nothing above `224.0.0.0/4` is free, so `240.0.0.0/4` has the same one below.
const OUTSIDE_IPV4_BLOCKS: &[Judged] = &[
    ("0.0.0.0/8", &["1.0.0.0"]),
    ("10.0.0.0/8", &["9.255.255.255", "11.0.0.0"]),
    ("100.64.0.0/10", &["100.63.255.255", "100.128.0.0"]),
    ("127.0.0.0/8", &["126.255.255.255", "128.0.0.0"]),
    ("169.254.0.0/16", &["169.253.255.255", "169.255.0.0"]),
    ("172.16.0.0/12", &["172.15.255.255", "172.32.0.0"]),
    ("192.0.0.0/24", &["191.255.255.255", "192.0.1.0"]),
    ("192.0.2.0/24", &["192.0.1.255", "192.0.3.0"]),
    ("192.88.99.0/24", &["192.88.98.255", "192.88.100.0"]),
    ("192.168.0.0/16", &["192.167.255.255", "192.169.0.0"]),
    ("198.18.0.0/15", &["198.17.255.255", "198.20.0.0"]),
    ("198.51.100.0/24", &["198.51.99.255", "198.51.101.0"]),
    ("203.0.113.0/24", &["203.0.112.255", "203.0.114.0"]),
    ("224.0.0.0/4", &["223.255.255.255"]),
    ("240.0.0.0/4", &["223.255.255.255"]),
];

/// The edges of `2000::/3`, and the nearest addresses outside each block taken out of it.
const PUBLIC_IPV6: &[Judged] = &[
    (
        "2000::/3",
        &["2000::", "3fff:ffff:ffff:ffff:ffff:ffff:ffff:ffff"],
    ),
    (
        "2001::/23",
        &["2000:ffff:ffff:ffff:ffff:ffff:ffff:ffff", "2001:200::"],
    ),
    (
        "2001:db8::/32",
        &["2001:db7:ffff:ffff:ffff:ffff:ffff:ffff", "2001:db9::"],
    ),
    (
        "2002::/16",
        &["2001:ffff:ffff:ffff:ffff:ffff:ffff:ffff", "2003::"],
    ),
    (
        "3fff::/20",
        &["3ffe:ffff:ffff:ffff:ffff:ffff:ffff:ffff", "3fff:1000::"],
    ),
];

/// The nearest addresses outside `2000::/3`, the edges of each block taken out of it, and the
/// addresses of one computer, of a private network and of a link.
const NOT_PUBLIC_IPV6: &[Judged] = &[
    (
        "2000::/3",
        &["1fff:ffff:ffff:ffff:ffff:ffff:ffff:ffff", "4000::"],
    ),
    (
        "2001::/23",
        &["2001::", "2001:1ff:ffff:ffff:ffff:ffff:ffff:ffff"],
    ),
    (
        "2001:db8::/32",
        &["2001:db8::", "2001:db8:ffff:ffff:ffff:ffff:ffff:ffff"],
    ),
    (
        "2002::/16",
        &["2002::", "2002:ffff:ffff:ffff:ffff:ffff:ffff:ffff"],
    ),
    (
        "3fff::/20",
        &["3fff::", "3fff:fff:ffff:ffff:ffff:ffff:ffff:ffff"],
    ),
    ("loopback", &["::1"]),
    ("unique local", &["fc00::1"]),
    ("link local", &["fe80::1"]),
];

/// The addresses of `rows` that are not judged as `public` says.
fn misjudged(rows: &[Judged], public: bool) -> Vec<String> {
    rows.iter()
        .flat_map(|(block, addresses)| addresses.iter().map(move |address| (block, address)))
        .filter(|(_, address)| is_public(address.parse().expect("an IP address")) != public)
        .map(|(block, address)| format!("{address} ({block}): public must be {public}"))
        .collect()
}

#[test]
fn edges_of_each_ipv4_block() {
    let wrong = [
        misjudged(INSIDE_IPV4_BLOCKS, false),
        misjudged(OUTSIDE_IPV4_BLOCKS, true),
    ]
    .concat();

    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn edges_of_each_ipv6_block() {
    let wrong = [
        misjudged(PUBLIC_IPV6, true),
        misjudged(NOT_PUBLIC_IPV6, false),
    ]
    .concat();

    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn ipv4_address_inside_an_ipv6_one() {
    let not_public: &[Judged] = &[
        ("NAT64 of 10.0.0.1", &["64:ff9b::a00:1"]),
        ("beside NAT64, with 8.8.8.8", &["64:ff9b::1:808:808"]),
        ("8.8.8.8 mapped", &["::ffff:8.8.8.8"]),
        ("6to4 of 8.8.8.8", &["2002:808:808::1"]),
    ];

    let wrong = [
        misjudged(&[("NAT64 of 8.8.8.8", &["64:ff9b::808:808"])], true),
        misjudged(not_public, false),
    ]
    .concat();

    assert!(wrong.is_empty(), "{wrong:#?}");
}
