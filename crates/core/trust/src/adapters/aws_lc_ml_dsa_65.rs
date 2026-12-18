// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Native ML-DSA-65 signature checks through `aws-lc-rs`.

use aws_lc_rs::signature::{ML_DSA_65, UnparsedPublicKey};

use crate::domain::AlgorithmId;
use crate::ports::SignatureAlgorithm;

/// Verifies `ml-dsa-65` signatures with `aws-lc-rs` (native targets only).
#[derive(Debug, Clone, Copy)]
pub struct AwsLcMlDsa65;

impl SignatureAlgorithm for AwsLcMlDsa65 {
    fn id(&self) -> AlgorithmId {
        AlgorithmId::MlDsa65
    }

    fn verify(&self, public_key: &[u8], message: &[u8], signature: &[u8]) -> bool {
        UnparsedPublicKey::new(&ML_DSA_65, public_key)
            .verify(message, signature)
            .is_ok()
    }
}
