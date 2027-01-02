// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Unit of an amount in a plan": the number of an amount is the one that was given and the one
//! that is sent, and its unit is beside it.

use std::error::Error;

use nolishido_engine::Plan;
use serde_json::{Value, json};

use crate::built_engine::sample_engine;
use crate::sample_pack::{COPY_ORDER, sample_pack_with};
use crate::shown_plan::plan;
use crate::what_a_plan_shows::add_portuguese;

/// Makes `copies` of `copy-order` count `item`, in bundles when the item is one, which has the name `Atlas`. The
/// first language is not the one of the plans.
fn count_bundles(manifest: &mut Value) {
    let catalog = &mut manifest["catalog"];
    catalog["catalog_schema"] = json!(3);
    catalog["kinds"]["bundle-id"] =
        json!({ "is": "pattern", "pattern": "B-[0-9]+", "hint": { "en": "A bundle" } });
    catalog["kinds"]["item"]["values"] = json!(["LAW", "B-12"]);
    catalog["kinds"]["item"]["aliases"] = json!({ "Atlas": "B-12" });
    catalog["kinds"]["number"]["max"] = json!(1_000);
    let copies = &mut catalog["types"][COPY_ORDER]["inputs"][1];
    copies["counts"] = json!("item");
    copies["units"] = json!([{ "of": "bundle-id", "name": { "en": "bundles" } }]);
    add_portuguese(manifest);
    manifest["catalog"]["languages"] = json!(["pt-BR", "en"]);
}

/// The values of a plan, each as it was given and as it is sent, with its unit.
fn values_and_units(plan: &Plan) -> Value {
    plan.inputs()
        .iter()
        .map(|input| {
            json!({
                "name": input.name, "given": input.given, "sent": input.sent, "unit": input.unit
            })
        })
        .collect()
}

/// What the plan of 1000 copies of each of `items` shows, or why the pack does not load.
fn copies_of<const COUNT: usize>(items: [&str; COUNT]) -> Result<[Value; COUNT], Box<dyn Error>> {
    let pack = sample_pack_with(count_bundles)?;
    let engine = sample_engine();
    Ok(items.map(|item| {
        let given = [("copies", "1000"), ("item", item)];
        plan(&engine, &pack, "copy-order", &given)
            .map_or_else(|refused| json!(refused), |plan| values_and_units(&plan))
    }))
}

#[test]
fn amount_with_a_unit_of_its_own() {
    let plans = copies_of(["Atlas", "LAW"]).map_err(|error| error.to_string());

    assert_eq!(
        plans,
        Ok([
            json!([
                { "name": "item", "given": "Atlas", "sent": "B-12", "unit": null },
                { "name": "copies", "given": "1000", "sent": "1000", "unit": "bundles" }
            ]),
            json!([
                { "name": "item", "given": "LAW", "sent": "LAW", "unit": null },
                { "name": "copies", "given": "1000", "sent": "1000", "unit": null }
            ])
        ])
    );
}
