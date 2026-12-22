// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "A pack keeps its publisher": the install compares the publisher of the pack with the
//! one recorded for its full pack id. A version of the sample pack has been seen, seeded through
//! `SeenVersions::record` or installed; the publishers list lists the sample publisher and another one, both
//! allowed the sample API host; and each pack is correctly signed by the publisher it names and
//! listed in the registry index.

use std::error::Error;

use nolishido_trust::{InMemorySeenVersions, PublisherId, SeenVersions as _, TrustError, Version};
use serde_json::{Value, json};

use crate::acquired_chain::AcquiredChain;
use crate::install_of_a_signed_version::{Recorded, install_signed_version};
use crate::publishers_list_payload::{publishers_list_text, sample_publisher_keys};
use crate::registry_index_payload::{ListedPack, registry_index_text};
use crate::sample_pack::{SAMPLE_API_HOST, SAMPLE_PACK_ID, SAMPLE_PUBLISHER_ID, sample_manifest};
use crate::signed_envelope::{PACK_PAYLOAD_TYPE, signed_text_by};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_TWO};
use crate::versions_seen_of_the_sample_pack::{sample_pack_item, sample_pack_seen_at};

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

/// Installs `envelope`, listed as the sample pack at `version`, once version `seen_version`, signed by
/// the sample publisher, has been seen and with the publisher `recorded`. The outer error is a fixture
/// failure.
fn installed_after(
    seen_version: u64,
    envelope: &str,
    version: u64,
    recorded: Option<&str>,
) -> Result<Outcome, Box<dyn Error>> {
    let seen = sample_pack_seen_at(seen_version)?;
    let result = install_listed(&seen, envelope, version, recorded)?;
    Ok(Outcome {
        result,
        highest: seen
            .highest(&sample_pack_item()?)
            .map_err(TrustError::from)?,
    })
}

/// The code of the refusal, or `Ok` when accepted, of `envelope`, listed as the sample pack at
/// `version`, with the versions `seen` and the publisher `recorded`. The outer error is a fixture
/// failure.
fn install_listed(
    seen: &InMemorySeenVersions,
    envelope: &str,
    version: u64,
    recorded: Option<&str>,
) -> Result<Result<(), String>, Box<dyn Error>> {
    let pack = ListedPack {
        id: SAMPLE_PACK_ID,
        version,
        envelope,
    };
    let chain = AcquiredChain::nolishido(&list_of_both_publishers()?, |list_text| {
        registry_index_text(list_text, &pack)
    })?;
    let recorded = recorded.map(|publisher| PublisherId::new(publisher.to_owned()));
    Ok(chain
        .install_recorded(envelope, seen, recorded.as_ref())
        .map(|_| ())
        .map_err(|error| error.code()))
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

#[test]
fn lower_version_with_no_publisher_recorded_is_refused() {
    let seen = InMemorySeenVersions::default();
    let keys = sample_publisher_keys();
    let install = |version| {
        install_signed_version(&seen, &keys, &keys, version, Recorded::Nobody)
            .expect("the registry index lists the version")
    };
    assert_eq!(install(3), Ok(()), "version 3 is seen");

    let version_2 = install(2);

    assert_eq!(version_2, Err("PublisherNotRecorded".to_owned()));
}

#[test]
fn replaced_keys_do_not_make_a_pack_look_new() {
    let seen = InMemorySeenVersions::default();
    let install = |keys: &SigningKeySet, version| {
        install_signed_version(&seen, keys, keys, version, Recorded::Nobody)
            .expect("the registry index lists the version")
    };
    assert_eq!(
        install(&sample_publisher_keys(), 3),
        Ok(()),
        "version 3 is seen"
    );
    let new_keys = SigningKeySet::new(&[0xa3, 0xa4], THRESHOLD_TWO);

    let version_2 = install(&new_keys, 2);
    let version_3 = install(&new_keys, 3);

    let refused = Err("PublisherNotRecorded".to_owned());
    assert_eq!(
        [version_2, version_3],
        [refused.clone(), refused],
        "version 2, then version 3"
    );
}

#[test]
fn version_already_seen_of_another_publisher_is_refused_with_no_publisher_recorded() {
    let seen = InMemorySeenVersions::default();
    let install = |publisher, keys: &SigningKeySet| {
        let version_3 = pack_of(publisher, keys, 3).expect("the sample manifest is a JSON object");
        install_listed(&seen, &version_3, 3, None).expect("the registry index lists version 3")
    };
    assert_eq!(
        install(SAMPLE_PUBLISHER_ID, &sample_publisher_keys()),
        Ok(()),
        "version 3 of the sample publisher is seen"
    );

    let of_the_other_publisher = install(OTHER_PUBLISHER_ID, &other_publisher_keys());

    assert_eq!(
        of_the_other_publisher,
        Err("PublisherNotRecorded".to_owned())
    );
}

#[test]
fn floor_below_the_highest_version_seen_is_not_enough_with_no_publisher_recorded() {
    const A: u8 = 0xa1;
    const B: u8 = 0xa2;
    const C: u8 = 0xa3;
    const D: u8 = 0xa4;
    let before = SigningKeySet::new(&[A, B, C], THRESHOLD_TWO);
    let after = SigningKeySet::new(&[D, B, C], THRESHOLD_TWO);
    let seen = InMemorySeenVersions::default();
    let install = |listed: &SigningKeySet, signers: [u8; 2], version, recorded| {
        let signers = SigningKeySet::new(&signers, THRESHOLD_TWO);
        install_signed_version(&seen, listed, &signers, version, recorded)
            .expect("the registry index lists the version")
    };
    let history = [
        install(&before, [B, C], 3, Recorded::Nobody),
        install(&before, [A, B], 999, Recorded::SamplePublisher),
    ];
    assert_eq!(history, [Ok(()), Ok(())], "versions 3 and 999 are seen");

    let version_3 = install(&after, [C, D], 3, Recorded::Nobody);

    assert_eq!(version_3, Err("PublisherNotRecorded".to_owned()));
}
