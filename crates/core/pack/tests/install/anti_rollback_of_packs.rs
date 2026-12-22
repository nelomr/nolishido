// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Anti-rollback of packs": the install keeps the highest version seen of every
//! full pack id, keyed `VersionedItem::Pack` by the registry index's trust root id and the pack id,
//! refuses a lower version, accepts an equal one, records the version only after every other
//! install check and refuses the pack when the seen versions cannot be read or written. A version
//! seen is seeded through `SeenVersions::record`. Each pack version is listed in the valid
//! chain's registry index with that version, its size and its hash.

use nolishido_pack::PackError;
use nolishido_trust::{
    InMemorySeenVersions, PackId, PublisherId, SeenVersions as _, SeenVersionsUnavailable,
    TrustError, Version, VersionedItem,
};
use serde_json::json;

use crate::acquired_chain::{AcquiredChain, nolishido_root_id};
use crate::edited_sample_pack::signed_sample_pack_with;
use crate::registry_index_payload::ListedPack;
use crate::sample_pack::{SAMPLE_PACK_ID, SAMPLE_PUBLISHER_ID};
use crate::unreadable_seen_versions::UnreadableSeenVersions;
use crate::unwritable_seen_versions::UnwritableSeenVersions;

/// The version of the sample pack seen before the install.
const SEEN_VERSION: u64 = 3;

/// The seen-versions key of the sample pack under the Nolishido root.
fn sample_pack_key() -> Result<VersionedItem, TrustError> {
    Ok(VersionedItem::Pack {
        root: nolishido_root_id()?,
        pack: PackId::new(SAMPLE_PACK_ID.to_owned()),
    })
}

/// Seen versions holding `version` for `key`, recorded through the port.
fn seen_at(
    key: &VersionedItem,
    version: u64,
) -> Result<InMemorySeenVersions, SeenVersionsUnavailable> {
    let seen = InMemorySeenVersions::default();
    seen.record(key, Version::new(version))?;
    Ok(seen)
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
    let key = sample_pack_key().expect("the Nolishido root metadata is trusted");
    let seen = seen_at(&key, SEEN_VERSION).expect("version 3 of the pack is recorded");
    let envelope = sample_pack_at(2).expect("the sample manifest is a JSON object");
    let chain = chain_listing(&envelope, 2).expect("the registry index lists version 2");

    let result = chain.install(&envelope, &seen);

    assert!(
        matches!(result, Err(PackError::Rollback)),
        "expected Rollback, got {result:?}"
    );
}

#[test]
fn equal_pack_version_is_accepted() {
    let key = sample_pack_key().expect("the Nolishido root metadata is trusted");
    let seen = seen_at(&key, SEEN_VERSION).expect("version 3 of the pack is recorded");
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
    let second = chain_2.install(&version_2, &no_version_seen);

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
    let key = sample_pack_key().expect("the Nolishido root metadata is trusted");
    let seen = seen_at(&key, SEEN_VERSION).expect("version 3 of the pack is recorded");
    // Version 4 requires a module that the install, with only the sample module built in, lacks.
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("version".to_owned(), json!(4));
        manifest.insert("required_modules".to_owned(), json!(["missing-module"]));
    })
    .expect("the sample manifest is a JSON object");
    let chain = chain_listing(&envelope, 4).expect("the registry index lists version 4");
    let publisher = PublisherId::new(SAMPLE_PUBLISHER_ID.to_owned());

    let result = chain.install_recorded(&envelope, &seen, Some(&publisher));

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
