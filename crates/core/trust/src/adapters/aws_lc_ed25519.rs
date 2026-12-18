// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Native Ed25519 signature checks through `aws-lc-rs`.

use aws_lc_rs::signature::{ED25519, UnparsedPublicKey};

use crate::domain::AlgorithmId;
use crate::ports::SignatureAlgorithm;

/// Verifies `ed25519` signatures with `aws-lc-rs` (native targets only).
#[derive(Debug, Clone, Copy)]
pub struct AwsLcEd25519;

impl SignatureAlgorithm for AwsLcEd25519 {
    fn id(&self) -> AlgorithmId {
        AlgorithmId::Ed25519
    }

    fn verify(&self, public_key: &[u8], message: &[u8], signature: &[u8]) -> bool {
        UnparsedPublicKey::new(&ED25519, public_key)
            .verify(message, signature)
            .is_ok()
    }
}
