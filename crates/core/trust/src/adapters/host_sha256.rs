// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! SHA-256 answered by the injected host (wasm only).

use super::host_answer::host_digest;
use super::wasm_host::{Host, read_host_answer};
use crate::domain::DigestUnavailable;
use crate::ports::Digest;

/// Computes SHA-256 through the injected host's answer.
#[derive(Debug, Clone)]
pub struct HostSha256 {
    host: Host,
}

impl HostSha256 {
    /// Holds the host the caller injects.
    #[must_use]
    pub fn new(host: Host) -> Self {
        Self { host }
    }
}

impl Digest for HostSha256 {
    fn sha256(&self, data: &[u8]) -> Result<[u8; 32], DigestUnavailable> {
        host_digest(read_host_answer(self.host.sha256(data)))
    }
}
