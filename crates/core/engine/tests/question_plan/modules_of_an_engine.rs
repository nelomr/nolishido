// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Modules of an engine".

use nolishido_engine::{Engine, InputGuard};
use serde_json::json;

use crate::built_engine::{AskedTexts, recorded_check, recorded_detector};
use crate::sample_pack::sample_manifest_with;
use crate::signed_pack::loaded;

#[test]
fn pack_loads_only_with_the_modules_it_requires() {
    let manifest = sample_manifest_with(|manifest| {
        manifest["required_modules"] = json!(["sample-detector", "sample-check"]);
    })
    .expect("the sample manifest is JSON");
    let asked = AskedTexts::default();
    let guard = || InputGuard::new(vec![recorded_detector("sample-detector", &asked)]);
    let engines = [
        Engine::new(guard(), vec![recorded_check("sample-check", &asked)]),
        Engine::new(guard(), vec![]),
    ];

    let loads = engines.map(|engine| {
        loaded(&manifest, &engine.modules())
            .map(|_| ())
            .map_err(|error| error.code())
    });

    assert_eq!(loads, [Ok(()), Err("ModuleNotBuiltIn".to_owned())]);
}
