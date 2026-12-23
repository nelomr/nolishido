// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "An amount goes with what it counts".

use nolishido_engine::PlanRequest;
use serde_json::{Value, json};

use crate::built_engine::sample_engine;
use crate::sample_pack::{COPY_ORDER, sample_pack_with};
use crate::shown_plan::{refused_for, values, verdict};

/// Makes `copies` of `copy-order` count `item`.
fn count_items(manifest: &mut Value) {
    manifest["catalog"]["catalog_schema"] = json!(2);
    manifest["catalog"]["types"][COPY_ORDER]["inputs"][1]["counts"] = json!("item");
}

#[test]
fn amount_of_nothing() {
    let pack = sample_pack_with(count_items).expect("the pack where `copies` counts `item` loads");
    let with_item_required = sample_pack_with(|manifest| {
        count_items(manifest);
        manifest["catalog"]["types"][COPY_ORDER]["inputs"][0]["required"] = json!(true);
    })
    .expect("the pack where `item` is also required loads");
    let engine = sample_engine();
    let verdict_of = |given: &[(&str, &str)]| verdict(&engine, &pack, "copy-order", given);

    assert_eq!(
        [
            verdict_of(&[("copies", "5")]),
            verdict_of(&[("copies", "5"), ("item", "LAW")]),
            verdict_of(&[("item", "LAW")]),
            verdict_of(&[]),
        ],
        [refused_for("Input.Missing", "item"), Ok(()), Ok(()), Ok(())]
    );
    let copies_alone = values(&[("copies", "5")]);
    let request = PlanRequest::new("copy-order", "en", &copies_alone);
    assert_eq!(
        engine.plan(&pack, &request).err(),
        engine.plan(&with_item_required, &request).err(),
        "what an amount counts and a required input are missing in the same way"
    );
}
