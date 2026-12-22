// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Name and legal text in every declared language": the sample catalog declares only `en`;
//! each pack is signed by the sample publisher and listed in the valid chain.

use serde_json::json;

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::valid_chain::installed;

#[test]
fn missing_or_undeclared_language_is_refused() {
    let cases = [
        (
            "no name",
            "identity",
            json!({ "name": {} }),
            "Member.NameLanguages",
        ),
        (
            "a name in en and fr",
            "identity",
            json!({ "name": { "en": "Sample pack", "fr": "Exemple" } }),
            "Member.NameLanguages",
        ),
        (
            "a legal text only in EN",
            "disclaimer",
            json!({ "text": { "EN": "Sample disclaimer." } }),
            "Member.DisclaimerLanguages",
        ),
        (
            "no legal text",
            "disclaimer",
            json!({ "text": {} }),
            "Member.DisclaimerLanguages",
        ),
    ];

    let results = cases.each_ref().map(|(case, section, value, _)| {
        let envelope = signed_sample_pack_with(|manifest| {
            manifest.insert((*section).to_owned(), value.clone());
        })
        .expect("the sample manifest is a JSON object");
        let install = installed(&envelope).expect("the valid chain lists the pack");
        (*case, install)
    });

    assert_eq!(
        results,
        cases.map(|(case, _, _, code)| (case, Err(code.to_owned())))
    );
}
