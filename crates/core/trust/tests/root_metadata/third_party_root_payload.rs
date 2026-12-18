// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Third-party root metadata payloads listing the `root`, `publishers` and `registry` roles (or
//! naming one more), of keys distinct from the primary root's (or with the primary root's `root`
//! keys and threshold), at a chosen version, with or without a `registry_url`; the list of trust roots holding the primary root; the import of a
//! third-party root into it; and verification for a role against an imported third-party root.

// Third-party roots exist only with the third-party root switch.
#![cfg(feature = "third-party-roots")]

use nolishido_trust::{
    AwsLcSha256, Role, RootKind, TrustError, TrustRoot, TrustRootId, TrustRoots, VerifiedEnvelope,
};
use serde_json::{Map, Value, json};

use crate::root_payload::{
    PrimaryRoles, ROOT_PAYLOAD_TYPE, RootRole, THRESHOLD_ONE, THRESHOLD_TWO, signed_by, verify,
    with_fake_algorithms,
};

/// The seeds of the two `root` keys of the third-party root, distinct from every primary key.
pub const ROOT_SEEDS: [u8; 2] = [0xb1, 0xb2];

/// A valid HTTPS registry location of the third-party root.
const REGISTRY_URL: &str = "https://registry.example.org/";

const VERSION: u64 = 1;
const EXPIRES_AT: u64 = 1_893_456_000;

/// The three roles a third-party root may name.
pub struct ThirdPartyRoles {
    pub root: RootRole,
    pub publishers: RootRole,
    pub registry: RootRole,
}

impl ThirdPartyRoles {
    /// `root`: two keys of [`ROOT_SEEDS`], threshold 2; `publishers` and `registry`: one key,
    /// threshold 1.
    pub fn third_party() -> Self {
        Self {
            root: RootRole::new(&ROOT_SEEDS, THRESHOLD_TWO),
            publishers: RootRole::new(&[0xc1], THRESHOLD_ONE),
            registry: RootRole::new(&[0xd1], THRESHOLD_ONE),
        }
    }

    /// Three roles of distinct keys, none shared with `third_party` nor with the primary root,
    /// with the same key counts and thresholds: the roles of the third-party root metadata that
    /// rotates from it.
    pub fn successor() -> Self {
        Self {
            root: RootRole::new(&[0xb3, 0xb4], THRESHOLD_TWO),
            publishers: RootRole::new(&[0xc2], THRESHOLD_ONE),
            registry: RootRole::new(&[0xd2], THRESHOLD_ONE),
        }
    }

    /// The roles of `third_party` whose `root` role holds the primary root's `root` keys and
    /// threshold, so the root metadata has the primary root's trust root id.
    pub fn holding_the_primary_root_keys() -> Self {
        Self {
            root: PrimaryRoles::primary().root,
            ..Self::third_party()
        }
    }

    /// The members of root metadata version 1 listing these roles, with a `registry_url`.
    pub fn payload(&self) -> Map<String, Value> {
        self.payload_at(VERSION)
    }

    /// The members of root metadata `version` listing these roles, with a `registry_url`.
    pub fn payload_at(&self, version: u64) -> Map<String, Value> {
        with_registry_url(members(version, self.roles()))
    }

    /// The members of root metadata version 1 listing these roles and the role `name` of
    /// `named`, with a `registry_url`.
    pub fn payload_naming(&self, name: &str, named: &RootRole) -> Map<String, Value> {
        self.payload_naming_at(VERSION, name, named)
    }

    /// The members of root metadata `version` listing these roles and the role `name` of
    /// `named`, with a `registry_url`.
    pub fn payload_naming_at(
        &self,
        version: u64,
        name: &str,
        named: &RootRole,
    ) -> Map<String, Value> {
        let mut roles = self.roles();
        roles.insert(name.to_owned(), named.listed());
        with_registry_url(members(version, roles))
    }

    /// The members of root metadata version 1 listing these roles, with no `registry_url`.
    pub fn payload_without_registry_url(&self) -> Map<String, Value> {
        self.payload_without_registry_url_at(VERSION)
    }

    /// The members of root metadata `version` listing these roles, with no `registry_url`.
    pub fn payload_without_registry_url_at(&self, version: u64) -> Map<String, Value> {
        members(version, self.roles())
    }

    /// These roles as the `roles` member lists them.
    fn roles(&self) -> Map<String, Value> {
        let mut roles = Map::new();
        roles.insert("root".to_owned(), self.root.listed());
        roles.insert("publishers".to_owned(), self.publishers.listed());
        roles.insert("registry".to_owned(), self.registry.listed());
        roles
    }

    /// A root metadata envelope carrying `payload`, signed with both algorithms by a threshold of
    /// these roles' `root` keys.
    pub fn signed(&self, payload: Map<String, Value>) -> String {
        signed_by(&[&self.root], ROOT_PAYLOAD_TYPE, payload)
    }
}

/// The members of root metadata `version` listing `roles`.
fn members(version: u64, roles: Map<String, Value>) -> Map<String, Value> {
    let mut members = Map::new();
    members.insert("version".to_owned(), json!(version));
    members.insert("expires_at".to_owned(), json!(EXPIRES_AT));
    members.insert("roles".to_owned(), Value::Object(roles));
    members
}

/// `members` with the third-party root's `registry_url`.
fn with_registry_url(mut members: Map<String, Value>) -> Map<String, Value> {
    members.insert("registry_url".to_owned(), json!(REGISTRY_URL));
    members
}

/// The trust root id `verify_root` gives `envelope`, independently of the import.
pub fn verified_id(envelope: &str) -> Result<TrustRootId, TrustError> {
    verify(envelope).map(|root| root.id().clone())
}

/// The list of trust roots holding only the primary root, and the primary root's id.
pub fn primary_trust_roots() -> Result<(TrustRoots, TrustRootId), TrustError> {
    let roles = PrimaryRoles::primary();
    let primary = verify(&roles.signed_by_root(ROOT_PAYLOAD_TYPE, roles.payload()))?;
    let primary_id = primary.id().clone();
    TrustRoots::new(primary).map(|trust_roots| (trust_roots, primary_id))
}

/// Each trust root of `trust_roots`, in order, as its id and kind.
pub fn listed(trust_roots: &TrustRoots) -> Vec<(TrustRootId, RootKind)> {
    trust_roots
        .roots()
        .map(|root| (root.root().id().clone(), root.kind()))
        .collect()
}

/// Imports `envelope` into `trust_roots` with the `confirmed` fingerprint and both fake
/// algorithms, giving the added root's id and kind.
pub fn import(
    trust_roots: &mut TrustRoots,
    envelope: &str,
    confirmed: &TrustRootId,
) -> Result<(TrustRootId, RootKind), TrustError> {
    with_fake_algorithms(|algorithms| {
        trust_roots
            .import(envelope.as_bytes(), confirmed, algorithms, &AwsLcSha256)
            .map(|root| (root.root().id().clone(), root.kind()))
    })
}

/// The third-party root metadata version 1 of `roles` imported, with its trust root id as
/// fingerprint, into the list of trust roots holding the primary root.
pub fn imported_trust_roots(roles: &ThirdPartyRoles) -> Result<TrustRoots, TrustError> {
    let envelope = roles.signed(roles.payload());
    let confirmed = verified_id(&envelope)?;
    let (mut trust_roots, _) = primary_trust_roots()?;
    import(&mut trust_roots, &envelope, &confirmed)?;
    Ok(trust_roots)
}

/// The third-party root of `trust_roots`, imported after the primary root.
pub fn imported(trust_roots: &TrustRoots) -> Option<&TrustRoot> {
    trust_roots
        .roots()
        .find(|root| root.kind() == RootKind::ThirdParty)
}

/// Verifies `envelope` for `role` against `trust_root` with both fake algorithms.
pub fn verify_for(
    trust_root: &TrustRoot,
    role: Role,
    envelope: &str,
) -> Result<VerifiedEnvelope, TrustError> {
    with_fake_algorithms(|algorithms| trust_root.verify_for(role, envelope.as_bytes(), algorithms))
}
