// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Anti-rollback of packs": the install keeps the highest version seen of every
//! full pack id, whoever signed it and per key that signed it, refuses a version below the highest one
//! that a threshold of the publisher's current keys have reached, accepts an equal one, records the
//! version only after every other install check and refuses the pack when the seen versions cannot be
//! read or written. A version seen is seeded through `SeenVersions::record`, or installed when the keys
//! of the publisher are replaced after it. Each pack version is listed in the valid chain's registry
//! index with that version, its size and its hash.

use nolishido_pack::PackError;
use nolishido_trust::{InMemorySeenVersions, PublisherId, SeenVersions as _, TrustError, Version};
use serde_json::json;

use crate::acquired_chain::AcquiredChain;
use crate::edited_sample_pack::signed_sample_pack_with;
use crate::install_of_a_signed_version::{Recorded, install_signed_version};
use crate::publishers_list_payload::sample_publisher_keys;
use crate::registry_index_payload::ListedPack;
use crate::sample_pack::{SAMPLE_PACK_ID, SAMPLE_PUBLISHER_ID};
use crate::seen_versions_cut_after_a_write::SeenVersionsCutAfterAWrite;
use crate::signing_key_set::{SigningKeySet, THRESHOLD_TWO};
use crate::unreadable_seen_versions::UnreadableSeenVersions;
use crate::unwritable_seen_versions::UnwritableSeenVersions;
use crate::versions_seen_of_the_sample_pack::{sample_pack_item, sample_pack_seen_at};

/// The version of the sample pack seen before the install.
const SEEN_VERSION: u64 = 3;

fn sample_publisher() -> PublisherId {
    PublisherId::new(SAMPLE_PUBLISHER_ID.to_owned())
}

/// The sample pack at manifest `version`, signed by the sample publisher.
fn sample_pack_at(version: u64) -> Result<String, serde_json::Error> {
    signed_sample_pack_with(|manifest| {
        manifest.insert("version".to_owned(), json!(version));
    })
}

/// The valid chain whose registry index lists `envelope` as the sample pack at `version`.
fn chain_listing(envelope: &str, version: u64) -> Result<AcquiredChain, TrustError> {
    AcquiredChain::listing(&ListedPack {
        id: SAMPLE_PACK_ID,
        version,
        envelope,
    })
}

#[test]
fn rolled_back_pack_is_refused() {
    let seen = sample_pack_seen_at(SEEN_VERSION).expect("version 3 of the pack is recorded");
    let envelope = sample_pack_at(2).expect("the sample manifest is a JSON object");
    let chain = chain_listing(&envelope, 2).expect("the registry index lists version 2");

    let result = chain.install_recorded(&envelope, &seen, Some(&sample_publisher()));

    assert!(
        matches!(result, Err(PackError::Rollback)),
        "expected Rollback, got {result:?}"
    );
}

#[test]
fn equal_pack_version_is_accepted() {
    let seen = sample_pack_seen_at(SEEN_VERSION).expect("version 3 of the pack is recorded");
    let envelope = sample_pack_at(SEEN_VERSION).expect("the sample manifest is a JSON object");
    let chain = chain_listing(&envelope, SEEN_VERSION).expect("the registry index lists version 3");

    let result = chain.install(&envelope, &seen);

    assert!(
        matches!(&result, Ok(installed) if installed.version() == Version::new(SEEN_VERSION)),
        "expected version 3 accepted, got {result:?}"
    );
}

#[test]
fn installed_pack_version_raises_the_floor() {
    let no_version_seen = InMemorySeenVersions::default();
    let version_3 = sample_pack_at(3).expect("the sample manifest is a JSON object");
    let version_2 = sample_pack_at(2).expect("the sample manifest is a JSON object");
    let chain_3 = chain_listing(&version_3, 3).expect("the registry index lists version 3");
    let chain_2 = chain_listing(&version_2, 2).expect("the registry index lists version 2");

    let first = chain_3.install(&version_3, &no_version_seen);
    let second = chain_2.install_recorded(&version_2, &no_version_seen, Some(&sample_publisher()));

    assert!(
        matches!(&first, Ok(installed) if installed.version() == Version::new(3)),
        "expected version 3 accepted, got {first:?}"
    );
    assert!(
        matches!(second, Err(PackError::Rollback)),
        "expected version 2 refused as Rollback, got {second:?}"
    );
}

#[test]
fn pack_version_is_recorded_only_after_every_install_check() {
    let key = sample_pack_item().expect("the Nolishido root metadata is trusted");
    let seen = sample_pack_seen_at(SEEN_VERSION).expect("version 3 of the pack is recorded");
    // Version 4 requires a module that the install, with only the sample module built in, lacks.
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("version".to_owned(), json!(4));
        manifest.insert("required_modules".to_owned(), json!(["missing-module"]));
    })
    .expect("the sample manifest is a JSON object");
    let chain = chain_listing(&envelope, 4).expect("the registry index lists version 4");

    let result = chain.install_recorded(&envelope, &seen, Some(&sample_publisher()));

    assert!(
        matches!(result, Err(PackError::ModuleNotBuiltIn)),
        "expected ModuleNotBuiltIn, got {result:?}"
    );
    assert_eq!(
        seen.highest(&key).ok().flatten(),
        Some(Version::new(SEEN_VERSION)),
        "the highest version seen of the pack is still 3"
    );
}

#[test]
fn unavailable_seen_versions_refuse_the_pack() {
    let envelope = sample_pack_at(1).expect("the sample manifest is a JSON object");
    let chain = chain_listing(&envelope, 1).expect("the registry index lists version 1");

    let unreadable = chain.install(&envelope, &UnreadableSeenVersions);
    let unwritable = chain.install(&envelope, &UnwritableSeenVersions);

    assert!(
        matches!(
            unreadable,
            Err(PackError::Trust(TrustError::SeenVersionsUnavailable(_)))
        ),
        "expected Trust(SeenVersionsUnavailable) when unreadable, got {unreadable:?}"
    );
    assert!(
        matches!(
            unwritable,
            Err(PackError::Trust(TrustError::SeenVersionsUnavailable(_)))
        ),
        "expected Trust(SeenVersionsUnavailable) when unwritable, got {unwritable:?}"
    );
}

#[test]
fn version_signed_by_a_replaced_key_of_the_publisher_is_no_floor() {
    let old_keys = SigningKeySet::new(&[0xa1, 0xa2], THRESHOLD_TWO);
    let new_keys = SigningKeySet::new(&[0xa3, 0xa4], THRESHOLD_TWO);
    let seen = InMemorySeenVersions::default();
    let install = |keys: &SigningKeySet, version, recorded| {
        install_signed_version(&seen, keys, keys, version, recorded)
            .expect("the registry index lists the version")
    };
    let history = [
        install(&old_keys, 3, Recorded::Nobody),
        install(&old_keys, 999, Recorded::SamplePublisher),
    ];
    assert_eq!(history, [Ok(()), Ok(())], "versions 3 and 999 are seen");

    let version_4 = install(&new_keys, 4, Recorded::SamplePublisher);

    assert_eq!(version_4, Ok(()));
}

#[test]
fn kept_keys_of_the_publisher_keep_the_floor() {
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

    let version_2 = install(&after, [C, D], 2, Recorded::SamplePublisher);
    let version_3 = install(&after, [C, D], 3, Recorded::SamplePublisher);

    assert_eq!(
        [version_2, version_3],
        [Err("Rollback".to_owned()), Ok(())],
        "version 2, then version 3"
    );
}

#[test]
fn install_cut_by_the_store_can_be_tried_again() {
    let keys = sample_publisher_keys();
    let seen = SeenVersionsCutAfterAWrite::new();
    let install = || {
        install_signed_version(&seen, &keys, &keys, 3, Recorded::Nobody)
            .expect("the registry index lists version 3")
    };

    let cut = install();
    seen.work_again();
    let tried_again = install();

    assert_eq!(
        [cut, tried_again],
        [Err("Trust.SeenVersionsUnavailable".to_owned()), Ok(())],
        "the install that was cut, then the next one"
    );
}
