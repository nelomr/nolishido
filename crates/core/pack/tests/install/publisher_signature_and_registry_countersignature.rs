// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Publisher signature and registry countersignature": the
//! install accepts a pack only when the registry index pinned the publishers list given with it,
//! the index entry of the requested pack id matches the envelope's size and SHA-256 and the
//! manifest's id and version, and the envelope is signed by a threshold of the keys of the
//! publisher the manifest names. Each pack breaks only what its scenario names.

use nolishido_pack::{EntryField, PackError};
use nolishido_trust::{InMemorySeenVersions, PackId, Review, TrustError, Version};
use serde_json::{Value, json};

use crate::acquired_chain::{AcquiredChain, nolishido_root_id};
use crate::edited_sample_pack::signed_sample_pack_with;
use crate::publishers_list_payload::{LIST_VERSION, acquired_list, publishers_list_text};
use crate::registry_index_payload::{ListedPack, acquired_index, registry_index_text};
use crate::sample_pack::{SAMPLE_PACK_ID, SAMPLE_PACK_VERSION, sample_manifest};
use crate::signed_envelope::{PACK_PAYLOAD_TYPE, signed_text_by};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_TWO};
use crate::trusted_root::NolishidoRoles;
use crate::valid_chain::ValidChain;

/// The JSON text that opens the base64 payload of an envelope.
const PAYLOAD_OPENING: &str = r#""payload":""#;

/// `envelope` with the first character of its base64 payload replaced by another base64
/// character: one byte changed, the length kept and the envelope still well formed. `None` when
/// the envelope carries no payload.
fn with_one_payload_byte_changed(envelope: &str) -> Option<String> {
    let at = envelope.find(PAYLOAD_OPENING)? + PAYLOAD_OPENING.len();
    let replacement = if envelope.get(at..)?.starts_with('e') {
        "f"
    } else {
        "e"
    };
    let mut changed = envelope.to_owned();
    changed.replace_range(at..=at, replacement);
    Some(changed)
}

/// The sample pack entry for `envelope`: the sample pack id and version.
fn listed_sample(envelope: &str) -> ListedPack<'_> {
    ListedPack {
        id: SAMPLE_PACK_ID,
        version: SAMPLE_PACK_VERSION,
        envelope,
    }
}

#[test]
fn signed_sample_pack_is_installed() {
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");
    let nolishido = nolishido_root_id().expect("the Nolishido root metadata is trusted");

    let result = chain.install(&envelope);

    let installed = result.expect("expected the install accepted");
    assert_eq!(
        installed.full_id().root(),
        &nolishido,
        "the full id names the Nolishido root"
    );
    assert_eq!(
        installed.full_id().id(),
        &PackId::new(SAMPLE_PACK_ID.to_owned()),
        "the full id names the requested pack"
    );
    assert_eq!(installed.version(), Version::new(SAMPLE_PACK_VERSION));
    assert_eq!(
        installed.review(),
        Review::Reviewed,
        "the pack is reviewed by Nolishido"
    );
}

#[test]
fn tampered_pack_is_refused() {
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");
    let tampered =
        with_one_payload_byte_changed(&envelope).expect("the sample envelope carries a payload");
    assert_eq!(tampered.len(), envelope.len(), "only one byte is changed");
    assert_ne!(tampered, envelope, "one byte is changed");

    let result = chain.install(&tampered);

    assert!(
        matches!(
            result,
            Err(PackError::EntryMismatch {
                field: EntryField::Sha256,
                ..
            })
        ),
        "expected EntryMismatch(Sha256), got {result:?}"
    );
}

#[test]
fn pack_signed_by_another_publisher_is_refused() {
    let manifest = sample_manifest().expect("the sample manifest is a JSON object");
    // The manifest names the sample publisher; the envelope is signed only by another
    // publisher's keys.
    let another_publisher = SigningKeySet::new(&[0xb1, 0xb2], THRESHOLD_TWO);
    let envelope = signed_text_by(
        &another_publisher,
        PACK_PAYLOAD_TYPE,
        &Value::Object(manifest).to_string(),
    );
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");

    let result = chain.install(&envelope);

    assert!(
        matches!(result, Err(PackError::Trust(TrustError::ThresholdNotMet))),
        "expected Trust(ThresholdNotMet), got {result:?}"
    );
}

#[test]
fn pack_whose_size_differs_from_its_registry_entry_is_refused() {
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    let pack = listed_sample(&envelope);
    let chain = AcquiredChain::nolishido(&publishers_list_text(), |list_text| {
        let mut index: Value = serde_json::from_str(&registry_index_text(list_text, &pack))
            .expect("the registry index payload is JSON");
        index["packs"][0]["size"] = json!(envelope.len() + 1);
        index.to_string()
    })
    .expect("the registry index lists the pack with its hash and another size");

    let result = chain.install(&envelope, &InMemorySeenVersions::default());

    assert!(
        matches!(
            result,
            Err(PackError::EntryMismatch {
                field: EntryField::Size,
                ..
            })
        ),
        "expected EntryMismatch(Size), got {result:?}"
    );
}

#[test]
fn pack_whose_version_differs_from_its_registry_entry_is_refused() {
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("version".to_owned(), json!(2));
    })
    .expect("the sample manifest is a JSON object");
    let chain = AcquiredChain::listing(&ListedPack {
        id: SAMPLE_PACK_ID,
        version: 3,
        envelope: &envelope,
    })
    .expect("the registry index lists the pack as version 3 with its size and hash");

    let result = chain.install(&envelope, &InMemorySeenVersions::default());

    assert!(
        matches!(
            result,
            Err(PackError::EntryMismatch {
                field: EntryField::Version,
                ..
            })
        ),
        "expected EntryMismatch(Version), got {result:?}"
    );
}

#[test]
fn pack_whose_manifest_id_is_not_the_requested_id_is_refused() {
    // The valid chain lists the envelope under the sample pack id, which the install requests.
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("id".to_owned(), json!("other-pack"));
    })
    .expect("the sample manifest is a JSON object");
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");

    let result = chain.install(&envelope);

    assert!(
        matches!(
            result,
            Err(PackError::EntryMismatch {
                field: EntryField::Id,
                ..
            })
        ),
        "expected EntryMismatch(Id), got {result:?}"
    );
}

#[test]
fn pack_with_a_publishers_list_its_registry_index_does_not_pin_is_refused() {
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    let roles = NolishidoRoles::seeded();
    let trust_roots = roles.trust_roots().expect("the Nolishido root is trusted");
    let root = trust_roots.primary().root();
    let pinned_text = publishers_list_text();
    let pinned = acquired_list(&roles.publishers, root, &pinned_text)
        .expect("the pinned publishers list is acquired");
    let index_text = registry_index_text(&pinned_text, &listed_sample(&envelope));
    let registry_index = acquired_index(&roles.registry, root, &pinned, &index_text)
        .expect("the registry index pinning that list is acquired");
    // The same publishers, one list version later: another list than the pinned one.
    let mut other_list: Value =
        serde_json::from_str(&pinned_text).expect("the publishers list payload is JSON");
    other_list["version"] = json!(LIST_VERSION + 1);
    let other = acquired_list(&roles.publishers, root, &other_list.to_string())
        .expect("another publishers list of the Nolishido root is acquired");
    let chain = AcquiredChain::new(trust_roots, other, registry_index);

    let result = chain.install(&envelope, &InMemorySeenVersions::default());

    assert!(
        matches!(result, Err(PackError::Trust(TrustError::PinMismatch))),
        "expected Trust(PinMismatch), got {result:?}"
    );
}
