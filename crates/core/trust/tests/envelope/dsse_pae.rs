// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! DSSE v1 pre-authentication encoding, written from its definition so the tests sign
//! independently of the crate's own encoding.

/// `"DSSEv1" SP len(type) SP type SP len(body) SP body`, each `len` the ASCII decimal byte length.
pub fn dsse_v1_pae(payload_type: &str, payload: &[u8]) -> Vec<u8> {
    let header = format!(
        "DSSEv1 {} {payload_type} {} ",
        payload_type.len(),
        payload.len()
    );
    [header.as_bytes(), payload].concat()
}
