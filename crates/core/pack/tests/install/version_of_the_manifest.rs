// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Version of the manifest": the version is from 1 to 9,007,199,254,740,991; each pack is
//! signed by the sample publisher and listed in the registry index with its own version.

use std::error::Error;

use nolishido_trust::InMemorySeenVersions;
use serde_json::json;

use crate::acquired_chain::AcquiredChain;
use crate::edited_sample_pack::signed_sample_pack_with;
use crate::registry_index_payload::ListedPack;
use crate::sample_pack::SAMPLE_PACK_ID;

/// The code of the refusal when the sample pack at `version`, listed with that version, is installed;
/// `Ok` when it is accepted. The outer error is a fixture failure.
fn installed_at(version: u64) -> Result<Result<(), String>, Box<dyn Error>> {
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("version".to_owned(), json!(version));
    })?;
    let chain = AcquiredChain::listing(&ListedPack {
        id: SAMPLE_PACK_ID,
        version,
        envelope: &envelope,
    })?;
    Ok(chain
        .install(&envelope, &InMemorySeenVersions::default())
        .map(|_| ())
        .map_err(|error| error.code()))
}

#[test]
fn version_outside_its_range_is_refused() {
    let versions = [0, 9_007_199_254_740_992];

    let results = versions.map(|version| {
        let install = installed_at(version).expect("the registry index lists the version");
        (version, install)
    });

    assert_eq!(
        results,
        versions.map(|version| (version, Err("Member.Version".to_owned())))
    );
}

#[test]
fn highest_version_is_accepted() {
    let install =
        installed_at(9_007_199_254_740_991).expect("the registry index lists the version");

    assert_eq!(install, Ok(()));
}
