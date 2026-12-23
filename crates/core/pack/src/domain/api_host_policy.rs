// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! API host: the host a pack names is one its publisher allows, by exact string equality,
//! with no normalisation and no wildcards.

use nolishido_trust::ApiHost;

use super::PackError;

/// Accepts the pack's `host` when it equals one of the publisher's `allowed` hosts.
///
/// # Errors
///
/// [`PackError::ApiHostNotAllowed`] when it is not in `allowed`.
pub(crate) fn require_allowed_host(host: &ApiHost, allowed: &[ApiHost]) -> Result<(), PackError> {
    if allowed.contains(host) {
        Ok(())
    } else {
        Err(PackError::ApiHostNotAllowed)
    }
}
