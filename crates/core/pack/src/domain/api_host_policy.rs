// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! API hosts (G47): every host a pack names is one its publisher allows, by exact string equality,
//! with no normalisation and no wildcards.

use std::collections::BTreeSet;

use nolishido_trust::ApiHost;

use super::PackError;

/// Accepts the pack's `hosts` when each equals one of the publisher's `allowed` hosts.
///
/// # Errors
///
/// [`PackError::ApiHostNotAllowed`] when a host is not in `allowed`.
pub(crate) fn require_allowed_hosts(
    hosts: &BTreeSet<ApiHost>,
    allowed: &[ApiHost],
) -> Result<(), PackError> {
    if hosts.iter().all(|host| allowed.contains(host)) {
        Ok(())
    } else {
        Err(PackError::ApiHostNotAllowed)
    }
}
