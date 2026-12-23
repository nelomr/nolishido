// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "A plan knows the pack that it was made from".

use serde_json::json;

use crate::built_engine::sample_engine;
use crate::sample_pack::{sample_manifest_with, sample_pack, sample_pack_with};
use crate::shown_plan::plan;
use crate::signed_pack::{PUBLISHER_KEYS, loaded_signed_by};

#[test]
fn plan_and_four_loads_of_its_pack() {
    let engine = sample_engine();
    let first = sample_pack().expect("the sample pack loads");
    let plan = plan(&engine, &first, "branch-loans", &[("branch", "central")])
        .expect("the question is planned");
    let loaded_again = sample_pack().expect("the same bytes load again");
    let manifest = sample_manifest_with(|_| {}).expect("the sample manifest is JSON");
    let signed_again = loaded_signed_by(&PUBLISHER_KEYS[1], &manifest, &engine.modules())
        .expect("the pack signed by the second key loads");
    let second_version = sample_pack_with(|manifest| manifest["version"] = json!(2))
        .expect("version 2 of the pack loads");

    let made_from =
        [&first, &loaded_again, &signed_again, &second_version].map(|pack| plan.is_from(pack));

    assert_eq!(made_from, [true, true, false, false]);
}
