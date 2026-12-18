// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A fake `Digest` (CLAUDE.md section 6, "in-memory fakes for ports") that cannot compute any
//! SHA-256: scenario "Unavailable digest refuses the registry index".

use nolishido_trust::{Digest, DigestUnavailable};

/// A digest whose `sha256` always fails, as a wasm host without native crypto would.
pub struct UnavailableDigest;

impl Digest for UnavailableDigest {
    fn sha256(&self, _data: &[u8]) -> Result<[u8; 32], DigestUnavailable> {
        Err(DigestUnavailable)
    }
}
