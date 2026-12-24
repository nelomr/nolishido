// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirements "A plan knows the pack that it was made from" and "A request knows the pack that
//! it was made from".

use std::error::Error;
use std::sync::Arc;

use nolishido_engine::Engine;
use nolishido_pack::VerifiedPack;
use serde_json::json;

use crate::built_engine::sample_engine;
use crate::sample_pack::{sample_manifest_with, sample_pack, sample_pack_with};
use crate::shown_plan::plan;
use crate::signed_pack::{PUBLISHER_KEYS, loaded_signed_by};

/// The sample pack loaded, the same bytes loaded again, the same manifest signed by the other key
/// of its publisher, and version 2 of the pack.
fn four_loads(engine: &Engine) -> Result<[Arc<VerifiedPack>; 4], Box<dyn Error>> {
    let manifest = sample_manifest_with(|_| {})?;
    Ok([
        sample_pack()?,
        sample_pack()?,
        loaded_signed_by(&PUBLISHER_KEYS[1], &manifest, &engine.modules())?,
        sample_pack_with(|manifest| manifest["version"] = json!(2))?,
    ])
}

#[test]
fn plan_and_four_loads_of_its_pack() {
    let engine = sample_engine();
    let loads = four_loads(&engine).expect("each pack loads");
    let plan = plan(&engine, &loads[0], "branch-loans", &[("branch", "central")])
        .expect("the question is planned");

    let made_from = loads.each_ref().map(|pack| plan.is_from(pack));

    assert_eq!(made_from, [true, true, false, false]);
}

#[test]
fn request_and_four_loads_of_its_pack() {
    let engine = sample_engine();
    let loads = four_loads(&engine).expect("each pack loads");
    let request = plan(&engine, &loads[0], "branch-loans", &[("branch", "central")])
        .expect("the question is planned")
        .into_request();

    let made_from = loads.each_ref().map(|pack| request.is_from(pack));

    assert_eq!(
        made_from,
        [true, true, false, false],
        "by the same bytes, and not by another signature nor another version"
    );
}
