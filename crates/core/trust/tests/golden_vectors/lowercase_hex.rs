// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Byte strings of the golden vector files: lowercase hex of whole bytes (design.md "Golden vector
//! files").

use std::fmt::Write;

/// The bytes `hex` encodes, refused unless it is lowercase hex of whole bytes.
pub fn bytes_from_hex(hex: &str) -> Result<Vec<u8>, String> {
    let lowercase = hex
        .bytes()
        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    if !lowercase || !hex.len().is_multiple_of(2) {
        return Err(format!("not lowercase hex of whole bytes: {hex:?}"));
    }
    (0..hex.len())
        .step_by(2)
        .map(|start| {
            u8::from_str_radix(&hex[start..start + 2], 16).map_err(|error| error.to_string())
        })
        .collect()
}

/// The lowercase hex of `bytes`.
pub fn hex_from_bytes(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut hex, byte| {
        let _ = write!(hex, "{byte:02x}");
        hex
    })
}
