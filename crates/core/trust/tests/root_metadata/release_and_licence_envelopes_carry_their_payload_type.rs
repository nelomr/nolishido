// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Release and licence envelopes carry their payload type" (G14, R33): envelopes
//! verified for the `release`, `licence` and `timestamp` roles of the primary root through
//! `TrustRoot::verify_for`, with the reserved payload types of design.md "Distinct payload types";
//! the payloads stay opaque.

use nolishido_trust::{Role, TrustError, TrustRoots, VerifiedEnvelope};

use crate::root_payload::{
    PrimaryRoles, ROOT_PAYLOAD_TYPE, signed_text_by, verify, with_fake_algorithms,
};

const RELEASE_MANIFEST_PAYLOAD_TYPE: &str = "application/vnd.nolishido.release-manifest+json";
const LICENCE_TOKEN_PAYLOAD_TYPE: &str = "application/vnd.nolishido.licence+json";

const RELEASE_MANIFEST: &str = "opaque release manifest bytes";
const LICENCE_TOKEN: &str = "opaque licence token bytes";

/// The list of trust roots whose primary root delegates `roles`.
fn trust_roots_of(roles: &PrimaryRoles) -> Result<TrustRoots, TrustError> {
    verify(&roles.signed_by_root(ROOT_PAYLOAD_TYPE, roles.payload())).and_then(TrustRoots::new)
}

/// Verifies `envelope` for `role` against the primary root of `trust_roots` with both fake
/// algorithms.
fn verify_for(
    trust_roots: &TrustRoots,
    role: Role,
    envelope: &str,
) -> Result<VerifiedEnvelope, TrustError> {
    with_fake_algorithms(|algorithms| {
        trust_roots
            .primary()
            .verify_for(role, envelope.as_bytes(), algorithms)
    })
}

/// Whether `result` accepted an envelope of exactly `payload_type` carrying exactly `payload`.
fn accepted_as(
    result: &Result<VerifiedEnvelope, TrustError>,
    payload_type: &str,
    payload: &str,
) -> bool {
    matches!(
        result,
        Ok(verified)
            if verified.payload_type() == payload_type && verified.payload() == payload.as_bytes()
    )
}

#[test]
fn primary_root_release_and_licence_keys_sign_their_artefacts() {
    let roles = PrimaryRoles::primary();
    let trust_roots =
        trust_roots_of(&roles).expect("the primary root metadata delegating every role is trusted");
    let release_manifest = signed_text_by(
        &[&roles.release],
        RELEASE_MANIFEST_PAYLOAD_TYPE,
        RELEASE_MANIFEST,
    );
    let licence_token =
        signed_text_by(&[&roles.licence], LICENCE_TOKEN_PAYLOAD_TYPE, LICENCE_TOKEN);

    let release = verify_for(&trust_roots, Role::Release, &release_manifest);
    let licence = verify_for(&trust_roots, Role::Licence, &licence_token);

    assert!(
        accepted_as(&release, RELEASE_MANIFEST_PAYLOAD_TYPE, RELEASE_MANIFEST),
        "expected the release manifest accepted as signed, got {release:?}"
    );
    assert!(
        accepted_as(&licence, LICENCE_TOKEN_PAYLOAD_TYPE, LICENCE_TOKEN),
        "expected the licence token accepted as signed, got {licence:?}"
    );
}

#[test]
fn release_or_licence_envelope_with_another_payload_type_is_refused() {
    let roles = PrimaryRoles::primary();
    let trust_roots =
        trust_roots_of(&roles).expect("the primary root metadata delegating every role is trusted");
    let release_signed_licence_type =
        signed_text_by(&[&roles.release], LICENCE_TOKEN_PAYLOAD_TYPE, LICENCE_TOKEN);
    let licence_signed_release_type = signed_text_by(
        &[&roles.licence],
        RELEASE_MANIFEST_PAYLOAD_TYPE,
        RELEASE_MANIFEST,
    );

    let release = verify_for(&trust_roots, Role::Release, &release_signed_licence_type);
    let licence = verify_for(&trust_roots, Role::Licence, &licence_signed_release_type);

    assert!(
        matches!(release, Err(TrustError::WrongPayloadType)),
        "expected WrongPayloadType for the release role, got {release:?}"
    );
    assert!(
        matches!(licence, Err(TrustError::WrongPayloadType)),
        "expected WrongPayloadType for the licence role, got {licence:?}"
    );
}

#[test]
fn timestamp_envelope_with_another_payload_type_is_refused() {
    let roles = PrimaryRoles::primary();
    let trust_roots =
        trust_roots_of(&roles).expect("the primary root metadata delegating every role is trusted");
    let timestamp_signed_release_type = signed_text_by(
        &[&roles.timestamp],
        RELEASE_MANIFEST_PAYLOAD_TYPE,
        RELEASE_MANIFEST,
    );

    let timestamp = verify_for(
        &trust_roots,
        Role::Timestamp,
        &timestamp_signed_release_type,
    );

    assert!(
        matches!(timestamp, Err(TrustError::WrongPayloadType)),
        "expected WrongPayloadType for the timestamp role, got {timestamp:?}"
    );
}
