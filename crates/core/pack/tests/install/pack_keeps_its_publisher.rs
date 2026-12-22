// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "A pack keeps its publisher": the install compares the publisher of the pack with the
//! one recorded for its full pack id. A version of the sample pack has been seen, seeded through
//! `SeenVersions::record`; the publishers list lists the sample publisher and another one, both
//! allowed the sample API host; and each pack is correctly signed by the publisher it names and
//! listed in the registry index.

use std::error::Error;

use nolishido_trust::{
    InMemorySeenVersions, PackId, PublisherId, SeenVersions as _, TrustError, Version,
    VersionedItem,
};
use serde_json::{Value, json};

use crate::acquired_chain::{AcquiredChain, nolishido_root_id};
use crate::publishers_list_payload::{publishers_list_text, sample_publisher_keys};
use crate::registry_index_payload::{ListedPack, registry_index_text};
use crate::sample_pack::{SAMPLE_API_HOST, SAMPLE_PACK_ID, SAMPLE_PUBLISHER_ID, sample_manifest};
use crate::signed_envelope::{PACK_PAYLOAD_TYPE, signed_text_by};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_TWO};

const OTHER_PUBLISHER_ID: &str = "other-publisher";

fn other_publisher_keys() -> SigningKeySet {
    SigningKeySet::new(&[0xb1, 0xb2], THRESHOLD_TWO)
}

/// The payload text of the publishers list listing the sample publisher and the other one.
fn list_of_both_publishers() -> Result<String, serde_json::Error> {
    let mut other = other_publisher_keys().listed();
    other.insert("id".to_owned(), json!(OTHER_PUBLISHER_ID));
    other.insert("api_hosts".to_owned(), json!([SAMPLE_API_HOST]));
    let mut list: Value = serde_json::from_str(&publishers_list_text())?;
    if let Some(publishers) = list["publishers"].as_array_mut() {
        publishers.push(Value::Object(other));
    }
    Ok(list.to_string())
}

/// The sample pack at `version`, naming `publisher` and signed by its `keys`.
fn pack_of(
    publisher: &str,
    keys: &SigningKeySet,
    version: u64,
) -> Result<String, serde_json::Error> {
    let mut manifest = sample_manifest()?;
    manifest.insert("publisher".to_owned(), json!(publisher));
    manifest.insert("version".to_owned(), json!(version));
    let text = Value::Object(manifest).to_string();
    Ok(signed_text_by(keys, PACK_PAYLOAD_TYPE, &text))
}

/// What an install did: the code of its refusal, or `Ok` when accepted, and the highest version seen
/// of the pack after it.
struct Outcome {
    result: Result<(), String>,
    highest: Option<Version>,
}

/// Installs `envelope`, listed as the sample pack at `version`, once version `seen_version` has been
/// seen and with the publisher `recorded`. The outer error is a fixture failure.
fn installed_after(
    seen_version: u64,
    envelope: &str,
    version: u64,
    recorded: Option<&str>,
) -> Result<Outcome, Box<dyn Error>> {
    let pack = ListedPack {
        id: SAMPLE_PACK_ID,
        version,
        envelope,
    };
    let chain = AcquiredChain::nolishido(&list_of_both_publishers()?, |list_text| {
        registry_index_text(list_text, &pack)
    })?;
    let key = VersionedItem::Pack {
        root: nolishido_root_id()?,
        pack: PackId::new(SAMPLE_PACK_ID.to_owned()),
    };
    let seen = InMemorySeenVersions::default();
    seen.record(&key, Version::new(seen_version))
        .map_err(TrustError::from)?;
    let recorded = recorded.map(|publisher| PublisherId::new(publisher.to_owned()));
    let result = chain
        .install_recorded(envelope, &seen, recorded.as_ref())
        .map(|_| ())
        .map_err(|error| error.code());
    Ok(Outcome {
        result,
        highest: seen.highest(&key).map_err(TrustError::from)?,
    })
}

#[test]
fn pack_of_another_publisher_is_refused() {
    let version_2 = pack_of(OTHER_PUBLISHER_ID, &other_publisher_keys(), 2)
        .expect("the sample manifest is a JSON object");

    let outcome = installed_after(1, &version_2, 2, Some(SAMPLE_PUBLISHER_ID))
        .expect("the registry index lists version 2");

    assert_eq!(
        (outcome.result, outcome.highest),
        (Err("PublisherChanged".to_owned()), Some(Version::new(1)))
    );
}

#[test]
fn another_publisher_wins_over_a_rollback() {
    let version_1 = pack_of(OTHER_PUBLISHER_ID, &other_publisher_keys(), 1)
        .expect("the sample manifest is a JSON object");

    let outcome = installed_after(2, &version_1, 1, Some(SAMPLE_PUBLISHER_ID))
        .expect("the registry index lists version 1");

    assert_eq!(outcome.result, Err("PublisherChanged".to_owned()));
}

#[test]
fn update_from_the_recorded_publisher_is_accepted() {
    let version_2 = pack_of(SAMPLE_PUBLISHER_ID, &sample_publisher_keys(), 2)
        .expect("the sample manifest is a JSON object");

    let outcome = installed_after(1, &version_2, 2, Some(SAMPLE_PUBLISHER_ID))
        .expect("the registry index lists version 2");

    assert_eq!(outcome.result, Ok(()));
}

#[test]
fn update_with_no_publisher_recorded_is_refused() {
    let version_2 = pack_of(SAMPLE_PUBLISHER_ID, &sample_publisher_keys(), 2)
        .expect("the sample manifest is a JSON object");

    let outcome =
        installed_after(1, &version_2, 2, None).expect("the registry index lists version 2");

    assert_eq!(
        (outcome.result, outcome.highest),
        (
            Err("PublisherNotRecorded".to_owned()),
            Some(Version::new(1))
        )
    );
}

#[test]
fn version_already_seen_is_accepted_with_no_publisher_recorded() {
    let version_1 = pack_of(SAMPLE_PUBLISHER_ID, &sample_publisher_keys(), 1)
        .expect("the sample manifest is a JSON object");

    let outcome =
        installed_after(1, &version_1, 1, None).expect("the registry index lists version 1");

    assert_eq!(outcome.result, Ok(()));
}
