// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Failing host digest is refused" (pack-authoring, G99, G105): a `sha256` that throws,
//! answers asynchronously (a promise reads as `Other`) or answers anything but a `Uint8Array` of
//! exactly 32 bytes is `DigestUnavailable`; a `Uint8Array` of 32 bytes is the digest, byte for byte.

use nolishido_trust::{DigestUnavailable, HostAnswer, host_digest};

const SHA256_LEN: usize = 32;

/// 32 distinct non-zero bytes, so a mapping that drops or rewrites the host's bytes is caught.
const HOST_DIGEST: [u8; SHA256_LEN] = [
    0xa0, 0xa1, 0xa2, 0xa3, 0xa4, 0xa5, 0xa6, 0xa7, 0xa8, 0xa9, 0xaa, 0xab, 0xac, 0xad, 0xae, 0xaf,
    0xb0, 0xb1, 0xb2, 0xb3, 0xb4, 0xb5, 0xb6, 0xb7, 0xb8, 0xb9, 0xba, 0xbb, 0xbc, 0xbd, 0xbe, 0xbf,
];

#[test]
fn failing_host_digest_is_refused() {
    let failing_answers = [
        HostAnswer::Thrown,
        HostAnswer::Boolean(true),
        HostAnswer::Boolean(false),
        HostAnswer::Other,
        HostAnswer::Bytes(vec![0x5a; SHA256_LEN - 1]),
        HostAnswer::Bytes(vec![0x5a; SHA256_LEN + 1]),
        HostAnswer::Bytes(Vec::new()),
    ];

    for answer in failing_answers {
        let description = format!("{answer:?}");
        let result = host_digest(answer);
        assert!(
            matches!(result, Err(DigestUnavailable)),
            "expected the host answer {description} to be DigestUnavailable, got {result:?}"
        );
    }
    let result = host_digest(HostAnswer::Bytes(HOST_DIGEST.to_vec()));
    assert!(
        matches!(result, Ok(bytes) if bytes == HOST_DIGEST),
        "expected a Uint8Array of exactly 32 bytes to be that digest, got {result:?}"
    );
}
