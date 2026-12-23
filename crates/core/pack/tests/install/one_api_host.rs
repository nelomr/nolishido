// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirements "One API host" and "The API host can be read": the `api` section names exactly one host,
//! with equal ones counted once, and an installed pack and a loaded one give it; each pack is signed by
//! the sample publisher and listed in the registry index.

use std::error::Error;

use nolishido_trust::{AwsLcSha256, InMemorySeenVersions};
use serde_json::{Value, json};

use crate::acquired_chain::AcquiredChain;
use crate::edited_sample_pack::signed_sample_pack_with;
use crate::publishers_list_payload::publishers_list_text;
use crate::recorded_pack::{listed_publisher_keys, load, loaded, sample_record};
use crate::registry_index_payload::{ListedPack, registry_index_text};
use crate::sample_pack::{SAMPLE_PACK_ID, SAMPLE_PACK_VERSION};
use crate::valid_chain::ValidChain;

/// The hosts that the sample publisher may name.
const ALLOWED_HOSTS: [&str; 2] = ["api.example.org", "data.example.org"];

/// The sample pack whose `api` section names `hosts`.
fn signed_pack_naming(hosts: &[&str]) -> Result<String, serde_json::Error> {
    signed_sample_pack_with(|manifest| {
        manifest.insert("api".to_owned(), json!({ "hosts": hosts }));
    })
}

/// The code of the refusal when `envelope` is installed and its publisher allows both hosts; `Ok` when it
/// is accepted. The outer error is a fixture failure.
fn installed_with_both_allowed(envelope: &str) -> Result<Result<(), String>, Box<dyn Error>> {
    let mut list: Value = serde_json::from_str(&publishers_list_text())?;
    list["publishers"][0]["api_hosts"] = json!(ALLOWED_HOSTS);
    let pack = ListedPack {
        id: SAMPLE_PACK_ID,
        version: SAMPLE_PACK_VERSION,
        envelope,
    };
    let chain =
        AcquiredChain::nolishido(&list.to_string(), |text| registry_index_text(text, &pack))?;
    Ok(chain
        .install(envelope, &InMemorySeenVersions::default())
        .map(|_| ())
        .map_err(|error| error.code()))
}

#[test]
fn pack_with_no_host_or_with_two_is_refused() {
    let cases: [(&str, &[&str]); 2] = [("no host", &[]), ("two hosts", &ALLOWED_HOSTS)];

    let results = cases.map(|(case, hosts)| {
        let envelope = signed_pack_naming(hosts).expect("the sample manifest is a JSON object");
        let install =
            installed_with_both_allowed(&envelope).expect("the registry index lists the pack");
        let load = loaded(&envelope).expect("the publishers list lists the publisher");
        (case, install, load)
    });

    let refused = Err("Member.ApiHost".to_owned());
    assert_eq!(
        results,
        cases.map(|(case, _)| (case, refused.clone(), refused.clone()))
    );
}

#[test]
fn host_written_twice_is_one_host() {
    let envelope = signed_pack_naming(&["api.example.org", "api.example.org"])
        .expect("the sample manifest is a JSON object");

    let install =
        installed_with_both_allowed(&envelope).expect("the registry index lists the pack");

    assert_eq!(install, Ok(()));
}

#[test]
fn installed_and_loaded_pack_give_their_api_host() {
    let envelope =
        signed_pack_naming(&["api.example.org"]).expect("the sample manifest is a JSON object");
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");
    let publisher_keys = listed_publisher_keys().expect("the publishers list lists the publisher");
    let record = sample_record(&envelope).expect("the SHA-256 of the envelope is available");

    let installed = chain.install(&envelope).expect("the pack installs");
    let loaded = load(&record, &envelope, &publisher_keys, &AwsLcSha256).expect("the pack loads");

    assert_eq!(
        [installed.api_host().as_str(), loaded.api_host().as_str()],
        ["api.example.org", "api.example.org"]
    );
}
