// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Third-party registry over HTTPS only" (G7, G16): the verification scenarios of a
//! `registry_url`, and the primary root carrying one refused when the list of trust roots is built.

use nolishido_trust::{HttpsUrl, TrustError, TrustRoots, VerifiedRoot};
use serde_json::json;

use crate::root_payload::{PrimaryRoles, ROOT_PAYLOAD_TYPE, verify};

/// Verifies root metadata listing the five primary roles and carrying `registry_url`, correctly
/// signed by a threshold of its `root` keys.
fn verify_with_registry_url(registry_url: &str) -> Result<VerifiedRoot, TrustError> {
    let roles = PrimaryRoles::primary();
    let mut payload = roles.payload();
    payload.insert("registry_url".to_owned(), json!(registry_url));
    verify(&roles.signed_by_root(ROOT_PAYLOAD_TYPE, payload))
}

fn assert_not_https(registry_url: &str) {
    let result = verify_with_registry_url(registry_url);

    assert!(
        matches!(result, Err(TrustError::RegistryUrlNotHttps)),
        "expected RegistryUrlNotHttps for {registry_url:?}, got {result:?}"
    );
}

#[test]
fn non_https_registry_location_is_refused() {
    assert_not_https("http://example.org/registry");
}

#[test]
fn registry_location_without_a_scheme_is_refused() {
    assert_not_https("example.org/registry");
}

#[test]
fn registry_location_without_a_host_is_refused() {
    assert_not_https("https://");
}

#[test]
fn registry_location_with_user_information_is_refused() {
    assert_not_https("https://user@example.org/registry");
    assert_not_https("https://:secret@example.org/registry");
}

#[test]
fn upper_case_https_scheme_is_accepted() {
    let result = verify_with_registry_url("HTTPS://example.org/registry");

    let verified = result.expect("an upper-case HTTPS scheme is accepted");
    assert_eq!(
        verified.registry_url().map(HttpsUrl::as_str),
        Some("https://example.org/registry"),
        "expected the registry location in its canonical form"
    );
}

#[test]
fn primary_root_with_a_registry_location_is_refused() {
    let primary = verify_with_registry_url("https://example.org/registry").expect(
        "root metadata delegating all five roles with a registry location is correctly signed",
    );

    let result = TrustRoots::new(primary);

    assert!(
        matches!(result, Err(TrustError::PrimaryRegistryUrl)),
        "expected PrimaryRegistryUrl, got {result:?}"
    );
}
