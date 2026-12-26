// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A root that the real algorithms verify, for the tests of what gives no place to fake ones.

use serde_json::Value;

/// Envelopes signed with the real algorithms, a root version 1 with the six roles among them.
const SIGNED_ENVELOPES: &str = include_str!("../../../../trust/tests/golden/signed_envelopes.json");

/// The JSON bytes of the envelope of that root.
pub(super) fn really_signed_root() -> Vec<u8> {
    let vectors: Value = serde_json::from_str(SIGNED_ENVELOPES).expect("the signed envelopes");
    vectors["root"]["envelope"].to_string().into_bytes()
}
