// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeSet;

use nolishido_pack::VerifiedPack;
use nolishido_trust::ModuleId;

use super::PlanRefusal;

/// Accepts `pack` when each module it requires is one of `built_in`.
///
/// # Errors
///
/// [`PlanRefusal::Module`] with the first one that is not, in alphabetical order.
pub(super) fn require_modules(
    pack: &VerifiedPack,
    built_in: &BTreeSet<ModuleId>,
) -> Result<(), PlanRefusal> {
    match pack
        .required_modules()
        .find(|module| !built_in.contains(module))
    {
        Some(module) => Err(PlanRefusal::Module {
            module: module.clone(),
        }),
        None => Ok(()),
    }
}
