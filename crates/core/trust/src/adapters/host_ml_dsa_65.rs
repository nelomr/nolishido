// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! `ml-dsa-65` signature checks answered by the injected host (wasm only).

use super::host_answer::host_signature_is_valid;
use super::wasm_host::{Host, read_host_answer};
use crate::domain::AlgorithmId;
use crate::ports::SignatureAlgorithm;

/// Verifies `ml-dsa-65` signatures through the injected host's answer.
#[derive(Debug, Clone)]
pub struct HostMlDsa65 {
    host: Host,
}

impl HostMlDsa65 {
    /// Holds the host the caller injects.
    #[must_use]
    pub fn new(host: Host) -> Self {
        Self { host }
    }
}

impl SignatureAlgorithm for HostMlDsa65 {
    fn id(&self) -> AlgorithmId {
        AlgorithmId::MlDsa65
    }

    fn verify(&self, public_key: &[u8], message: &[u8], signature: &[u8]) -> bool {
        host_signature_is_valid(&read_host_answer(
            self.host.verify_ml_dsa_65(public_key, message, signature),
        ))
    }
}
