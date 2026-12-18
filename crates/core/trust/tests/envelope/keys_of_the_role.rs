// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Signatures count only for keys of the role". Each envelope carries both valid
//! signatures of its signing key, so a refusal can only come from that key not being one of the
//! role's keys.

use nolishido_trust::TrustError;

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
