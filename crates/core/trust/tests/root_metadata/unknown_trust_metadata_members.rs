// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirements "Unknown members refused in trust metadata" (its root metadata scenarios) and
//! "Null never stands for an absent member of root metadata".

use nolishido_trust::{MalformedReason, TrustError};
use serde_json::{Map, Value, json};

use crate::root_payload::{PrimaryRoles, ROOT_PAYLOAD_TYPE, verify};

/// The root metadata text of `payload` with its `root` role listed twice in `roles`, which a JSON
/// map cannot hold.
fn with_root_role_repeated(payload: &Map<String, Value>) -> String {
    let root = payload["roles"]["root"].to_string();
    Value::Object(payload.clone()).to_string().replacen(
        r#""roles":{"#,
        &format!(r#""roles":{{"root":{root},"#),
        1,
    )
}

/// The cases whose root metadata `roles` signed by a threshold of their `root` keys is not
/// refused as `Malformed(Shape)`, with what each verification returned.
fn not_refused_as_shape(
    roles: &PrimaryRoles,
    cases: Vec<(&'static str, String)>,
) -> Vec<(&'static str, Result<&'static str, TrustError>)> {
    cases
        .into_iter()
        .map(|(case, payload)| {
            let result = verify(&roles.signed_text_by_root(ROOT_PAYLOAD_TYPE, &payload));
            (case, result.map(|_| "trusted"))
        })
        .filter(|(_, result)| !matches!(result, Err(TrustError::Malformed(MalformedReason::Shape))))
        .collect()
}

#[test]
fn root_metadata_with_an_unknown_member_is_refused() {
    let roles = PrimaryRoles::primary();
    let payload = roles.payload();
    let comment = json!("not defined by the format");
    let mut at_top_level = payload.clone();
    at_top_level.insert("comment".to_owned(), comment.clone());
    let mut unknown_role_name = payload.clone();
    unknown_role_name["roles"]["auditors"] = payload["roles"]["root"].clone();
    let mut in_a_role = payload.clone();
    in_a_role["roles"]["root"]["comment"] = comment.clone();
    let mut in_a_key = payload.clone();
    in_a_key["roles"]["root"]["keys"][0]["comment"] = comment;

    let not_refused = not_refused_as_shape(
        &roles,
        vec![
            (
                "member at the top level",
                Value::Object(at_top_level).to_string(),
            ),
            (
                "unknown role name in roles",
                Value::Object(unknown_role_name).to_string(),
            ),
            ("member in a role", Value::Object(in_a_role).to_string()),
            ("member in a key", Value::Object(in_a_key).to_string()),
            (
                "root role repeated in roles",
                with_root_role_repeated(&payload),
            ),
        ],
    );

    assert!(
        not_refused.is_empty(),
        "expected Malformed(Shape) for every case, got {not_refused:?}"
    );
}

#[test]
fn root_metadata_given_as_a_non_object_json_value_is_refused() {
    let roles = PrimaryRoles::primary();
    let payload = roles.payload();
    let listed = &payload["roles"];
    let root_role = &listed["root"];
    let root_key = &root_role["keys"][0];
    let whole_payload = json!([payload["version"], payload["expires_at"], listed]);
    let mut role_map_as_array = payload.clone();
    role_map_as_array["roles"] = json!([
        listed["root"],
        listed["publishers"],
        listed["registry"],
        listed["release"],
        listed["licence"],
    ]);
    let mut root_role_as_array = payload.clone();
    root_role_as_array["roles"]["root"] = json!([root_role["keys"], root_role["threshold"]]);
    let mut root_key_as_array = payload.clone();
    root_key_as_array["roles"]["root"]["keys"][0] = json!([
        root_key["keyid"],
        root_key["ed25519"],
        root_key["ml_dsa_65"]
    ]);

    let not_refused = not_refused_as_shape(
        &roles,
        vec![
            ("payload as an array", whole_payload.to_string()),
            (
                "roles as an array",
                Value::Object(role_map_as_array).to_string(),
            ),
            (
                "a role as an array",
                Value::Object(root_role_as_array).to_string(),
            ),
            (
                "a key as an array",
                Value::Object(root_key_as_array).to_string(),
            ),
        ],
    );

    assert!(
        not_refused.is_empty(),
        "expected Malformed(Shape) at every level, got {not_refused:?}"
    );
}

#[test]
fn root_metadata_with_a_null_member_is_refused() {
    let roles = PrimaryRoles::primary();
    let payload = roles.payload();
    let mut registry_url = payload.clone();
    registry_url.insert("registry_url".to_owned(), Value::Null);
    let mut cases = vec![("registry_url", Value::Object(registry_url).to_string())];
    cases.extend(
        ["publishers", "registry", "release", "licence", "timestamp"].map(|role| {
            let mut with_null = payload.clone();
            with_null["roles"][role] = Value::Null;
            (role, Value::Object(with_null).to_string())
        }),
    );

    let not_refused = not_refused_as_shape(&roles, cases);

    assert!(
        not_refused.is_empty(),
        "expected Malformed(Shape) for every case, got {not_refused:?}"
    );
}
