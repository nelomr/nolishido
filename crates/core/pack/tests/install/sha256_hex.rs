// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Lowercase-hex SHA-256 of fixture bytes, computed in test code with the real `AwsLcSha256`
//! through the `Digest` port: key ids, the publishers list pin and the registry entries of packs.

use std::fmt::Write as _;

use nolishido_trust::{AwsLcSha256, Digest as _};

/// The lowercase hex of the SHA-256 of `data`. An unavailable digest gives an empty string, which
/// no 64-character hash equals, so the verifier refuses the fixture instead of accepting it.
pub fn sha256_hex(data: &[u8]) -> String {
    AwsLcSha256
        .sha256(data)
        .map_or_else(|_| String::new(), |digest| lowercase_hex(&digest))
}

fn lowercase_hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}
