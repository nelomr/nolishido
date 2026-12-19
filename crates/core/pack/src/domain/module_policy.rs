// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Required modules (G48): every module a pack requires is built in, by exact id.

use std::collections::BTreeSet;

use nolishido_trust::ModuleId;

use super::PackError;

/// Accepts the pack's required `modules` when each is one of the `built_in` modules.
///
/// # Errors
///
/// [`PackError::ModuleNotBuiltIn`] when a module is not in `built_in`.
pub(crate) fn require_built_in_modules(
    modules: &BTreeSet<ModuleId>,
    built_in: &BTreeSet<ModuleId>,
) -> Result<(), PackError> {
    if modules.is_subset(built_in) {
        Ok(())
    } else {
        Err(PackError::ModuleNotBuiltIn)
    }
}
