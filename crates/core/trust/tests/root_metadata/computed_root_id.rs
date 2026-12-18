// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Trust root ids of the fixtures with several distinct `root` keys, built per design.md "Root id"
//! independently of `TrustRootId::compute`: the label, the number of distinct key ids and the
//! `root` threshold, each as a big-endian `u64`, then the raw 32-byte digest of each distinct key
//! id sorted ascending, hashed with the real `AwsLcSha256` through the `Digest` port.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::num::NonZeroU32;

use nolishido_trust::{AwsLcSha256, Digest as _};

const ROOT_ID_LABEL: &[u8] = b"nolishido-root-id-v1";

/// The lowercase hex of the SHA-256 of the root id input of the distinct `key_ids` (lowercase hex
/// key ids) and `threshold`. A key id that is not hex, or an unavailable digest, gives an empty id,
/// which no computed trust root id equals, so the test fails instead of passing.
pub fn computed_root_id(key_ids: &[&str], threshold: NonZeroU32) -> String {
    let Some(digests) = key_ids
        .iter()
        .map(|key_id| bytes_from_hex(key_id))
        .collect::<Option<BTreeSet<Vec<u8>>>>()
    else {
        return String::new();
    };
    let count = u64::try_from(digests.len())
        .unwrap_or(u64::MAX)
        .to_be_bytes();
    let threshold = u64::from(threshold.get()).to_be_bytes();
    let input: Vec<u8> = [ROOT_ID_LABEL, &count, &threshold]
        .into_iter()
        .chain(digests.iter().map(Vec::as_slice))
        .flatten()
        .copied()
        .collect();
    AwsLcSha256
        .sha256(&input)
        .map_or_else(|_| String::new(), |digest| lowercase_hex(&digest))
}

fn bytes_from_hex(hex: &str) -> Option<Vec<u8>> {
    (0..hex.len())
        .step_by(2)
        .map(|start| u8::from_str_radix(hex.get(start..start + 2)?, 16).ok())
        .collect()
}

fn lowercase_hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}
