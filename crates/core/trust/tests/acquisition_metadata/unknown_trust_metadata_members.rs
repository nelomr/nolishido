// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Unknown members refused in trust metadata", its publishers list and registry index
//! scenarios.

use nolishido_trust::{AcquiredPublishersList, MalformedReason, TrustError, VerifiedRoot};
use serde_json::{Map, Value, json};

use crate::publishers_list_payload::{ListedPublisher, publishers_list_payload, verify_list};
use crate::registry_index_payload::{
    ListedPack, PINNED_LIST_SHA256, PINNED_LIST_VERSION, pinned_publishers_list,
    registry_index_payload, verify_index,
};
use crate::signed_envelope::{
    PUBLISHERS_LIST_PAYLOAD_TYPE, REGISTRY_INDEX_PAYLOAD_TYPE, signed_text_by,
};
use crate::trusted_root::RootRoles;

/// The cases whose payload text is not refused as `Malformed(Shape)` by `verify`, with what each
/// verification returned.
fn not_refused_as_shape<T>(
    cases: Vec<(&'static str, String)>,
    verify: impl Fn(&str) -> Result<T, TrustError>,
) -> Vec<(&'static str, Result<&'static str, TrustError>)> {
    cases
        .into_iter()
        .map(|(case, payload)| (case, verify(&payload).map(|_| "accepted")))
        .filter(|(_, result)| !matches!(result, Err(TrustError::Malformed(MalformedReason::Shape))))
        .collect()
}

/// The publishers list cases, each signed by a threshold of the `publishers` keys of `roles` and
/// verified against `root`, that are not refused as `Malformed(Shape)`.
fn publishers_list_not_refused_as_shape(
    roles: &RootRoles,
    root: &VerifiedRoot,
    cases: Vec<(&'static str, String)>,
) -> Vec<(&'static str, Result<&'static str, TrustError>)> {
    not_refused_as_shape(cases, |payload| {
        let envelope = signed_text_by(&[&roles.publishers], PUBLISHERS_LIST_PAYLOAD_TYPE, payload);
        verify_list(&envelope, root)
    })
}

/// The registry index cases, each signed by a threshold of the `registry` keys of `roles` and
/// verified against `root` and the acquired `publishers_list`, that are not refused as
/// `Malformed(Shape)`.
fn registry_index_not_refused_as_shape(
    roles: &RootRoles,
    root: &VerifiedRoot,
    publishers_list: &AcquiredPublishersList,
    cases: Vec<(&'static str, String)>,
) -> Vec<(&'static str, Result<&'static str, TrustError>)> {
    not_refused_as_shape(cases, |payload| {
        let envelope = signed_text_by(&[&roles.registry], REGISTRY_INDEX_PAYLOAD_TYPE, payload);
        verify_index(&envelope, root, publishers_list)
    })
}

fn publishers_list() -> Map<String, Value> {
    publishers_list_payload(&[ListedPublisher::acme()])
}

/// A registry index that pins the pinned publishers list.
fn registry_index() -> Map<String, Value> {
    registry_index_payload(
        PINNED_LIST_VERSION,
        PINNED_LIST_SHA256,
        &[ListedPack::new("weather-station", 3, 0xab, 40_960)],
    )
}

fn text(payload: Map<String, Value>) -> String {
    Value::Object(payload).to_string()
}

#[test]
fn publishers_list_with_an_unknown_member_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let payload = publishers_list();
    let comment = json!("not defined by the format");
    let mut at_top_level = payload.clone();
    at_top_level.insert("comment".to_owned(), comment.clone());
    let mut in_a_publisher = payload.clone();
    in_a_publisher["publishers"][0]["comment"] = comment.clone();
    let mut in_a_key = payload;
    in_a_key["publishers"][0]["keys"][0]["comment"] = comment;

    let not_refused = publishers_list_not_refused_as_shape(
        &roles,
        &root,
        vec![
            ("member at the top level", text(at_top_level)),
            ("member in a publisher", text(in_a_publisher)),
            ("member in a publisher key", text(in_a_key)),
        ],
    );

    assert!(
        not_refused.is_empty(),
        "expected Malformed(Shape) for every case, got {not_refused:?}"
    );
}

#[test]
fn registry_index_with_an_unknown_member_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    let payload = registry_index();
    let comment = json!("not defined by the format");
    let mut at_top_level = payload.clone();
    at_top_level.insert("comment".to_owned(), comment.clone());
    let mut in_the_pin = payload.clone();
    in_the_pin["publishers_list"]["comment"] = comment.clone();
    let mut in_a_pack = payload;
    in_a_pack["packs"][0]["comment"] = comment;

    let not_refused = registry_index_not_refused_as_shape(
        &roles,
        &root,
        &publishers_list,
        vec![
            ("member at the top level", text(at_top_level)),
            ("member in the publishers list pin", text(in_the_pin)),
            ("member in a pack", text(in_a_pack)),
        ],
    );

    assert!(
        not_refused.is_empty(),
        "expected Malformed(Shape) for every case, got {not_refused:?}"
    );
}

#[test]
fn publishers_list_given_as_a_non_object_json_value_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let payload = publishers_list();
    let publisher = &payload["publishers"][0];
    let key = &publisher["keys"][0];
    let whole_payload = json!([
        payload["version"],
        payload["expires_at"],
        payload["publishers"]
    ]);
    let mut publisher_as_array = payload.clone();
    publisher_as_array["publishers"][0] = json!([
        publisher["id"],
        publisher["keys"],
        publisher["threshold"],
        publisher["api_hosts"]
    ]);
    let mut key_as_array = payload.clone();
    key_as_array["publishers"][0]["keys"][0] =
        json!([key["keyid"], key["ed25519"], key["ml_dsa_65"]]);

    let not_refused = publishers_list_not_refused_as_shape(
        &roles,
        &root,
        vec![
            ("payload as an array", whole_payload.to_string()),
            ("a publisher as an array", text(publisher_as_array)),
            ("a publisher key as an array", text(key_as_array)),
        ],
    );

    assert!(
        not_refused.is_empty(),
        "expected Malformed(Shape) at every level, got {not_refused:?}"
    );
}

#[test]
fn registry_index_given_as_a_non_object_json_value_is_refused() {
    let roles = RootRoles::seeded();
    let root = roles.trusted_root().expect("the root metadata is trusted");
    let publishers_list =
        pinned_publishers_list(&roles, &root).expect("the pinned publishers list is acquired");
    let payload = registry_index();
    let pin = &payload["publishers_list"];
    let pack = &payload["packs"][0];
    let whole_payload = json!([
        payload["version"],
        payload["expires_at"],
        pin,
        payload["packs"]
    ]);
    let mut pin_as_array = payload.clone();
    pin_as_array["publishers_list"] = json!([pin["version"], pin["sha256"]]);
    let mut pack_as_array = payload.clone();
    pack_as_array["packs"][0] = json!([pack["id"], pack["version"], pack["sha256"], pack["size"]]);

    let not_refused = registry_index_not_refused_as_shape(
        &roles,
        &root,
        &publishers_list,
        vec![
            ("payload as an array", whole_payload.to_string()),
            ("the publishers list pin as an array", text(pin_as_array)),
            ("a pack as an array", text(pack_as_array)),
        ],
    );

    assert!(
        not_refused.is_empty(),
        "expected Malformed(Shape) at every level, got {not_refused:?}"
    );
}
