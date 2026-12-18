// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Signatures count only for keys of the role". Each envelope carries both valid
//! signatures of its signing key, so a refusal can only come from that key not being one of the
//! role's keys, or from the entries' `keyid` naming no key of the role.

use nolishido_trust::TrustError;

use crate::fake_signature_algorithm::FakeSignatureAlgorithm;
use crate::signing_key::{SigningKey, THRESHOLD_ONE, accepted_with_payload, role, verify_for};

#[test]
fn signature_by_a_key_of_another_role_is_refused() {
    let registry_key = SigningKey::new(0x11);
    let publishers_key = SigningKey::new(0x22);
    let registry = role(&[&registry_key], THRESHOLD_ONE);
    let publishers = role(&[&publishers_key], THRESHOLD_ONE);
    let signatures = registry_key.hybrid_entries();

    let result = verify_for(&publishers, &signatures);

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
    let as_registry = verify_for(&registry, &signatures);
    assert!(
        accepted_with_payload(&as_registry),
        "expected the envelope accepted for the registry role, got {as_registry:?}"
    );
}

#[test]
fn signature_by_an_unknown_key_is_refused() {
    let registry_key = SigningKey::new(0x11);
    let publishers_key = SigningKey::new(0x22);
    let unknown_key = SigningKey::new(0x33);
    let signatures = unknown_key.hybrid_entries();

    for (name, any_role) in [
        ("registry", role(&[&registry_key], THRESHOLD_ONE)),
        ("publishers", role(&[&publishers_key], THRESHOLD_ONE)),
    ] {
        let result = verify_for(&any_role, &signatures);

        assert!(
            matches!(result, Err(TrustError::ThresholdNotMet)),
            "{name}: expected ThresholdNotMet, got {result:?}"
        );
    }
}

#[test]
fn entry_whose_keyid_names_no_role_key_is_ignored() {
    let role_key = SigningKey::new(0x11);
    let unlisted_key = SigningKey::new(0x33);
    let the_role = role(&[&role_key], THRESHOLD_ONE);
    let signatures = [
        FakeSignatureAlgorithm::ed25519(),
        FakeSignatureAlgorithm::ml_dsa_65(),
    ]
    .map(|algorithm| unlisted_key.entry(algorithm.wire_id(), &role_key.signature(&algorithm)));

    let result = verify_for(&the_role, &signatures);

    assert!(
        matches!(result, Err(TrustError::ThresholdNotMet)),
        "expected ThresholdNotMet, got {result:?}"
    );
    let under_its_own_keyid = verify_for(&the_role, &role_key.hybrid_entries());
    assert!(
        accepted_with_payload(&under_its_own_keyid),
        "expected the same signatures accepted under the role key's keyid, got {under_its_own_keyid:?}"
    );
}
