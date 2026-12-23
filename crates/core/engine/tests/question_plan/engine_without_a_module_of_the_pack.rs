// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "An engine without a module of the pack makes no plan".

use nolishido_engine::{Engine, InputGuard, PlanRefusal, PlanRequest};
use serde_json::json;

use crate::built_engine::{AskedTexts, recorded_detector};
use crate::sample_pack::sample_pack_with;
use crate::shown_plan::values;

#[test]
fn pack_loaded_with_a_list_written_by_hand() {
    let pack = sample_pack_with(|manifest| {
        manifest["required_modules"] = json!(["sample-detector", "sample-check"]);
    })
    .expect("the pack loads with a list that names both modules");
    let asked = AskedTexts::default();
    let engine = Engine::new(
        InputGuard::new(vec![recorded_detector("sample-detector", &asked)]),
        vec![],
    );
    let given = values(&[("branch", "central")]);

    let refusal = engine
        .plan(&pack, &PlanRequest::new("branch-loans", "en", &given))
        .err();

    let missing_module = match &refusal {
        Some(PlanRefusal::Module { module, .. }) => Some(module.as_str()),
        _ => None,
    };
    assert_eq!(
        (refusal.as_ref().map(PlanRefusal::code), missing_module),
        (Some("Plan.Module"), Some("sample-check"))
    );
    assert_eq!(
        asked.list(),
        Vec::<String>::new(),
        "texts the detector read"
    );
}
