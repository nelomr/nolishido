// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_pack::VerifiedPack;

use super::given_value::GivenValue;
use super::{PlanRefusal, ValueCheck};

/// Accepts `values` when each of `checks` whose module `pack` requires says that every text they stand for is
/// genuine. The other checks are not asked.
///
/// # Errors
///
/// [`PlanRefusal::NotGenuine`] for the first value with a text that a check denies.
pub(super) fn require_genuine_values(
    checks: &[ValueCheck],
    pack: &VerifiedPack,
    values: &[GivenValue<'_>],
) -> Result<(), PlanRefusal> {
    let asked: Vec<_> = checks
        .iter()
        .filter(|check| {
            pack.required_modules()
                .any(|module| module.as_str() == check.module_id())
        })
        .collect();
    let is_genuine = |value: &GivenValue<'_>| {
        let kind = value.input.kind();
        value
            .items()
            .into_iter()
            .all(|text| asked.iter().all(|check| check.is_genuine(kind, text)))
    };
    match values.iter().find(|value| !is_genuine(value)) {
        Some(value) => Err(PlanRefusal::not_genuine(value.input)),
        None => Ok(()),
    }
}
