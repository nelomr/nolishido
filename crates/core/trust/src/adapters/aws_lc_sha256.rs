// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Native SHA-256 through `aws-lc-rs`.

use aws_lc_rs::digest::{SHA256, digest};

use crate::domain::DigestUnavailable;
use crate::ports::Digest;

/// Computes SHA-256 with `aws-lc-rs` (native targets only).
#[derive(Debug, Clone, Copy)]
pub struct AwsLcSha256;

impl Digest for AwsLcSha256 {
    fn sha256(&self, data: &[u8]) -> Result<[u8; 32], DigestUnavailable> {
        digest(&SHA256, data)
            .as_ref()
            .try_into()
            .map_err(|_| DigestUnavailable)
    }
}
