// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Native random bytes through `aws-lc-rs`.

use aws_lc_rs::error::Unspecified;
use aws_lc_rs::rand::{SecureRandom, SystemRandom};

use crate::domain::VaultError;
use crate::ports::RandomBytes;
use crate::ports::sealed::Sealed;

/// Fills buffers from the system's secure random generator with `aws-lc-rs`.
#[derive(Debug, Clone, Copy)]
pub struct AwsLcRandomBytes;

impl Sealed for AwsLcRandomBytes {}

impl RandomBytes for AwsLcRandomBytes {
    fn fill(&self, buffer: &mut [u8; 32]) -> Result<(), VaultError> {
        SystemRandom::new()
            .fill(buffer)
            .map_err(|Unspecified| VaultError::RandomUnavailable)
    }
}
