// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

#![cfg(feature = "third-party-roots")]

use super::{Role, RootKind, TrustError};

/// Whether a trust root of `kind` may name, or be used for, `role`: the primary root for
/// every role, a third-party root only for `root`, `publishers` and `registry`.
///
/// # Errors
///
/// [`TrustError::RoleOutOfScope`] with `role` when a third-party root names, or is used for,
/// `release`, `licence` or `timestamp`.
pub(crate) fn require_role_in_scope(kind: RootKind, role: Role) -> Result<(), TrustError> {
    match (kind, role) {
        (RootKind::Primary, _)
        | (RootKind::ThirdParty, Role::Root | Role::Publishers | Role::Registry) => Ok(()),
        (RootKind::ThirdParty, Role::Release | Role::Licence | Role::Timestamp) => {
            Err(TrustError::RoleOutOfScope(role))
        }
    }
}
