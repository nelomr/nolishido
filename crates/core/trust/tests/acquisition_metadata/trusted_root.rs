// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The trusted root of the scenarios: root metadata version 1 delegating the `root`,
//! `publishers` and `registry` roles (or all but one of the last two), verified through
//! `verify_root` against its own `root` keys; root metadata of another version, and its rotation
//! through `VerifiedRoot::rotate` to the roles of another `root` key, or to the same `root` key with
//! the `publishers` and `registry` roles kept, replaced or dropped.

use nolishido_trust::{AwsLcSha256, Role, TrustError, VerifiedRoot, verify_root};
use serde_json::{Map, Value, json};

use crate::signed_envelope::{ROOT_PAYLOAD_TYPE, signed_by, with_fake_algorithms};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_ONE, THRESHOLD_TWO};

const ROOT_VERSION: u64 = 1;
const ROTATED_VERSION: u64 = 2;
/// The `expires_at` of the trusted root unless a scenario chooses another.
pub const ROOT_EXPIRES_AT: u64 = 1_893_456_000;

/// The keys of the roles the trusted root delegates, each of distinct seeds.
pub struct RootRoles {
    pub root: SigningKeySet,
    pub publishers: SigningKeySet,
    pub registry: SigningKeySet,
}

impl RootRoles {
    /// `root`: one key, threshold 1; `publishers`: two keys, threshold 2; `registry`: one key,
    /// threshold 1.
    pub fn seeded() -> Self {
        Self {
            root: SigningKeySet::new(&[0x11], THRESHOLD_ONE),
            publishers: SigningKeySet::new(&[0x21, 0x22], THRESHOLD_TWO),
            registry: SigningKeySet::new(&[0x31], THRESHOLD_ONE),
        }
    }

    /// The roles of `seeded`, but with `publishers` as the keys and threshold of that role.
    pub fn seeded_with_publishers(publishers: SigningKeySet) -> Self {
        Self {
            publishers,
            ..Self::seeded()
        }
    }

    /// The roles of `seeded`, but with another `root` key (one key, threshold 1): the roles of
    /// another trust root that delegates the same `publishers` and `registry` keys.
    pub fn seeded_with_another_root_key() -> Self {
        Self {
            root: SigningKeySet::new(&[0x12], THRESHOLD_ONE),
            ..Self::seeded()
        }
    }

    /// Root metadata delegating the `root`, `publishers` and `registry` roles, signed by its
    /// `root` keys and verified.
    pub fn trusted_root(&self) -> Result<VerifiedRoot, TrustError> {
        self.root_delegating(ROOT_EXPIRES_AT, |_| true)
    }

    /// Root metadata version `version` delegating the `root`, `publishers` and `registry` roles,
    /// signed by its `root` keys and verified.
    pub fn trusted_root_at_version(&self, version: u64) -> Result<VerifiedRoot, TrustError> {
        let envelope = signed_by(
            &[&self.root],
            ROOT_PAYLOAD_TYPE,
            self.payload(version, ROOT_EXPIRES_AT, |_| true),
        );
        with_fake_algorithms(|algorithms| {
            verify_root(envelope.as_bytes(), algorithms, &AwsLcSha256)
        })
    }

    /// Root metadata version `version` delegating these `root`, `publishers` and `registry` roles,
    /// signed by the `root` keys of `trusted_roles` and by its own, accepted by rotation from
    /// `trusted`.
    pub fn rotated_from(
        &self,
        trusted: &VerifiedRoot,
        trusted_roles: &RootRoles,
        version: u64,
    ) -> Result<VerifiedRoot, TrustError> {
        let envelope = signed_by(
            &[&trusted_roles.root, &self.root],
            ROOT_PAYLOAD_TYPE,
            self.payload(version, ROOT_EXPIRES_AT, |_| true),
        );
        with_fake_algorithms(|algorithms| {
            trusted.rotate(envelope.as_bytes(), algorithms, &AwsLcSha256)
        })
    }

    /// The rotation of `trusted`, the root metadata version 1 of these roles, to version 2 with the
    /// same roles.
    pub fn rotated_keeping_every_role(
        &self,
        trusted: &VerifiedRoot,
    ) -> Result<VerifiedRoot, TrustError> {
        self.rotated_to(trusted, Some(&self.publishers), &self.registry)
    }

    /// The rotation of `trusted`, the root metadata version 1 of these roles, to version 2 with
    /// `publishers` as the keys and threshold of the `publishers` role.
    pub fn rotated_replacing_publishers(
        &self,
        trusted: &VerifiedRoot,
        publishers: &SigningKeySet,
    ) -> Result<VerifiedRoot, TrustError> {
        self.rotated_to(trusted, Some(publishers), &self.registry)
    }

    /// The rotation of `trusted`, the root metadata version 1 of these roles, to version 2 with
    /// `registry` as the keys and threshold of the `registry` role.
    pub fn rotated_replacing_registry(
        &self,
        trusted: &VerifiedRoot,
        registry: &SigningKeySet,
    ) -> Result<VerifiedRoot, TrustError> {
        self.rotated_to(trusted, Some(&self.publishers), registry)
    }

    /// The rotation of `trusted`, the root metadata version 1 of these roles, to version 2, which
    /// no longer delegates the `publishers` role.
    pub fn rotated_dropping_publishers(
        &self,
        trusted: &VerifiedRoot,
    ) -> Result<VerifiedRoot, TrustError> {
        self.rotated_to(trusted, None, &self.registry)
    }

    /// Root metadata version 2 delegating the `root` role of these roles, `registry` and, when
    /// there is one, `publishers`, signed by the `root` keys and accepted by rotation from
    /// `trusted`.
    fn rotated_to(
        &self,
        trusted: &VerifiedRoot,
        publishers: Option<&SigningKeySet>,
        registry: &SigningKeySet,
    ) -> Result<VerifiedRoot, TrustError> {
        let mut roles = vec![("root", &self.root), ("registry", registry)];
        roles.extend(publishers.map(|publishers| ("publishers", publishers)));
        let envelope = signed_by(
            &[&self.root],
            ROOT_PAYLOAD_TYPE,
            payload_delegating(ROTATED_VERSION, ROOT_EXPIRES_AT, roles),
        );
        with_fake_algorithms(|algorithms| {
            trusted.rotate(envelope.as_bytes(), algorithms, &AwsLcSha256)
        })
    }

    /// Root metadata delegating the `root`, `publishers` and `registry` roles and expiring at
    /// `expires_at`, signed by its `root` keys and verified.
    pub fn trusted_root_expiring_at(&self, expires_at: u64) -> Result<VerifiedRoot, TrustError> {
        self.root_delegating(expires_at, |_| true)
    }

    /// Root metadata delegating the `root`, `publishers` and `registry` roles except `missing`,
    /// signed by its `root` keys and verified.
    pub fn trusted_root_without(&self, missing: Role) -> Result<VerifiedRoot, TrustError> {
        self.root_delegating(ROOT_EXPIRES_AT, |role| role != missing)
    }

    fn root_delegating(
        &self,
        expires_at: u64,
        delegates: impl Fn(Role) -> bool,
    ) -> Result<VerifiedRoot, TrustError> {
        let envelope = signed_by(
            &[&self.root],
            ROOT_PAYLOAD_TYPE,
            self.payload(ROOT_VERSION, expires_at, delegates),
        );
        with_fake_algorithms(|algorithms| {
            verify_root(envelope.as_bytes(), algorithms, &AwsLcSha256)
        })
    }

    /// The members of root metadata version `version` expiring at `expires_at`, delegating the
    /// `root` role and those of the `publishers` and `registry` roles that `delegates` keeps.
    fn payload(
        &self,
        version: u64,
        expires_at: u64,
        delegates: impl Fn(Role) -> bool,
    ) -> Map<String, Value> {
        let roles = [
            ("root", Role::Root, &self.root),
            ("publishers", Role::Publishers, &self.publishers),
            ("registry", Role::Registry, &self.registry),
        ]
        .into_iter()
        .filter(|(_, role, _)| *role == Role::Root || delegates(*role))
        .map(|(name, _, set)| (name, set));
        payload_delegating(version, expires_at, roles)
    }
}

/// The members of root metadata version `version` expiring at `expires_at` and delegating `roles`,
/// each a role name with its keys and threshold.
fn payload_delegating<'a>(
    version: u64,
    expires_at: u64,
    roles: impl IntoIterator<Item = (&'a str, &'a SigningKeySet)>,
) -> Map<String, Value> {
    let roles: Map<String, Value> = roles
        .into_iter()
        .map(|(name, set)| {
            let (keys, threshold) = set.listed();
            (
                name.to_owned(),
                json!({ "keys": keys, "threshold": threshold }),
            )
        })
        .collect();
    let mut payload = Map::new();
    payload.insert("version".to_owned(), json!(version));
    payload.insert("expires_at".to_owned(), json!(expires_at));
    payload.insert("roles".to_owned(), Value::Object(roles));
    payload
}
