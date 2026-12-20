// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Release manifest read from the update response".

use nolishido_updater::UpdaterError;
use serde_json::{Value, json};

use crate::release_pair::ReleasePair;
use crate::release_payloads::NOW;
use crate::trusted_root::NolishidoRoles;
use crate::update_check::UpdateCheck;

#[test]
fn update_response_without_a_release_manifest_offers_nothing() {
    let roles = NolishidoRoles::seeded();
    let pair = ReleasePair::valid(&roles);
    let responses = [
        ("no release_manifest member", json!({})),
        (
            "release_manifest null",
            json!({ "release_manifest": Value::Null }),
        ),
        (
            "release_manifest as the envelope's JSON text",
            json!({ "release_manifest": pair.manifest.to_string() }),
        ),
    ];

    let not_missing: Vec<_> = responses
        .into_iter()
        .map(|(form, response)| {
            let check = UpdateCheck {
                response,
                ..UpdateCheck::of(&pair)
            };
            (form, check.verified_at(&roles, NOW))
        })
        .filter(|(_, result)| !matches!(result, Err(UpdaterError::ManifestMissing)))
        .collect();

    assert!(
        not_missing.is_empty(),
        "expected ManifestMissing for every form, got {not_missing:?}"
    );
}
