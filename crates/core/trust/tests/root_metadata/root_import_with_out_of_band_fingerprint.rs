// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Root import with out-of-band fingerprint": a third-party root is added
//! only when the confirmed fingerprint is its trust root id; a refused import adds nothing. The
//! "scoped to `publishers` and `registry`" half of "Matching fingerprint adds the root" is asserted
//! with role scoping. Requirement "Trust root ids listed once" (H-a/H-b): an import
//! whose trust root id is already listed, a third-party root's or the primary root's, is refused
//! and adds nothing. Requirement "Size of trust metadata is limited": an import over the limit is
//! refused and adds nothing.

// The scenarios are a build with the third-party root switch.
#![cfg(feature = "third-party-roots")]

use nolishido_trust::{RootKind, TrustError, TrustRootId};

use crate::root_payload::with_spaces_to;
use crate::signing_key::SigningKey;
use crate::third_party_root_payload::{
    ROOT_SEEDS, ThirdPartyRoles, import, imported_trust_roots, listed, primary_trust_roots,
    verified_id,
};

#[test]
fn fingerprint_mismatch_refuses_the_import() {
    let roles = ThirdPartyRoles::third_party();
    let envelope = roles.signed(roles.payload());
    let third_party_id =
        verified_id(&envelope).expect("the third-party root metadata is correctly signed");
    let (mut trust_roots, primary_id) =
        primary_trust_roots().expect("the list of trust roots holds the primary root");
    assert_ne!(primary_id, third_party_id, "the fingerprint is not its id");
    let before = listed(&trust_roots);

    let result = import(&mut trust_roots, &envelope, &primary_id);

    assert!(
        matches!(result, Err(TrustError::FingerprintMismatch)),
        "expected FingerprintMismatch, got {result:?}"
    );
    assert_eq!(
        listed(&trust_roots),
        before,
        "a refused import adds nothing"
    );
}

#[test]
fn matching_fingerprint_adds_the_root() {
    let roles = ThirdPartyRoles::third_party();
    let envelope = roles.signed(roles.payload());
    let third_party_id =
        verified_id(&envelope).expect("the third-party root metadata is correctly signed");
    let (mut trust_roots, primary_id) =
        primary_trust_roots().expect("the list of trust roots holds the primary root");

    let result = import(&mut trust_roots, &envelope, &third_party_id);

    assert_eq!(
        result.ok(),
        Some((third_party_id.clone(), RootKind::ThirdParty)),
        "expected the import to add the root as a third-party root"
    );
    assert_eq!(
        listed(&trust_roots),
        vec![
            (primary_id, RootKind::Primary),
            (third_party_id, RootKind::ThirdParty),
        ]
    );
}

#[test]
fn fingerprint_of_one_of_several_root_keys_refuses_the_import() {
    let roles = ThirdPartyRoles::third_party();
    let envelope = roles.signed(roles.payload());
    let one_key_id = SigningKey::new(ROOT_SEEDS[0]).declared_id().to_owned();
    let fingerprint = TrustRootId::parse(&one_key_id).expect("one key id is a fingerprint");
    assert_eq!(
        fingerprint.as_str(),
        one_key_id,
        "the key id of one root key"
    );
    let (mut trust_roots, _) =
        primary_trust_roots().expect("the list of trust roots holds the primary root");
    let before = listed(&trust_roots);

    let result = import(&mut trust_roots, &envelope, &fingerprint);

    assert!(
        matches!(result, Err(TrustError::FingerprintMismatch)),
        "expected FingerprintMismatch, got {result:?}"
    );
    assert_eq!(
        listed(&trust_roots),
        before,
        "a refused import adds nothing"
    );
}

#[test]
fn re_import_of_a_listed_trust_root_id_is_refused() {
    let roles = ThirdPartyRoles::third_party();
    let mut trust_roots =
        imported_trust_roots(&roles).expect("the third-party root is imported with its id");
    let envelope = roles.signed(roles.payload());
    let third_party_id =
        verified_id(&envelope).expect("the third-party root metadata is correctly signed");
    let before = listed(&trust_roots);
    assert!(
        before.contains(&(third_party_id.clone(), RootKind::ThirdParty)),
        "the third-party root is listed"
    );

    let result = import(&mut trust_roots, &envelope, &third_party_id);

    assert!(
        matches!(result, Err(TrustError::TrustRootAlreadyListed)),
        "expected TrustRootAlreadyListed, got {result:?}"
    );
    assert_eq!(
        listed(&trust_roots),
        before,
        "a refused import adds nothing"
    );
}

#[test]
fn import_with_the_primary_roots_id_is_refused() {
    let roles = ThirdPartyRoles::holding_the_primary_root_keys();
    let envelope = roles.signed(roles.payload());
    let id = verified_id(&envelope).expect("the third-party root metadata is correctly signed");
    let (mut trust_roots, primary_id) =
        primary_trust_roots().expect("the list of trust roots holds the primary root");
    assert_eq!(id, primary_id, "its trust root id is the primary root's");
    let before = listed(&trust_roots);

    let result = import(&mut trust_roots, &envelope, &id);

    assert!(
        matches!(result, Err(TrustError::TrustRootAlreadyListed)),
        "expected TrustRootAlreadyListed, got {result:?}"
    );
    assert_eq!(
        listed(&trust_roots),
        before,
        "a refused import adds nothing"
    );
}

#[test]
fn import_of_root_metadata_over_the_limit_is_refused() {
    let roles = ThirdPartyRoles::third_party();
    let envelope = roles.signed(roles.payload());
    let third_party_id =
        verified_id(&envelope).expect("the third-party root metadata is correctly signed");
    let (mut trust_roots, _) =
        primary_trust_roots().expect("the list of trust roots holds the primary root");
    let before = listed(&trust_roots);

    let result = import(
        &mut trust_roots,
        &with_spaces_to(1_048_577, envelope),
        &third_party_id,
    );

    assert_eq!(result.map_err(|error| error.code()), Err("Oversized.Root"));
    assert_eq!(
        listed(&trust_roots),
        before,
        "a refused import adds nothing"
    );
}
