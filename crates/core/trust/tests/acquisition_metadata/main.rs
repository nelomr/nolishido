// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Publishers list, registry index and acquisition gate scenarios, verified through
//! `verify_publishers_list` and `verify_registry_index` against a trusted root from `verify_root`,
//! with fake signature algorithms, seeded fake keys and the real `AwsLcSha256` for the pin; the
//! gate is driven through `acquire` with fake clocks and in-memory or failing seen versions.
//! Covered, one test per scenario:
//! - publishers list: accepted, signed by another role, a root without the role, another payload
//!   type, a repeated publisher id, a publisher with fewer keys than its threshold;
//! - registry index pinning the acquired publishers list: accepted, another list version, a
//!   different hash, a root without the role, another payload type, a repeated pack id, a
//!   malformed hash, an unavailable digest, and the acquired index's pack lookup;
//! - acquired registry index keeps its pin: paired with another publishers list;
//! - unknown members and non-object forms refused in the publishers list and the registry index;
//! - expired metadata refused for acquisition: root metadata, registry index, publishers list, and
//!   expiry judged at the update start time;
//! - anti-rollback of metadata: rolled-back publishers list and registry index, an equal version,
//!   the record only after every gate check, unreadable and unwritable seen versions, an acquired
//!   version raising the floor, a lower record leaving the highest seen unchanged, and after a root
//!   rotation: a version signed by a replaced key, the threshold of the current keys, the same keys
//!   kept and the role dropped; the floor of a key listed twice and of too few keys with a version;
//! - embedded minimum versions: a fresh install below the publishers list and the registry index
//!   minimum, and both kinds between the minimum and a higher version seen and between the version
//!   seen and a higher minimum, and the minimum after the keys are replaced;
//! - revocation by removal: a removed publisher looked up in the verified list, and the acquired
//!   list looking up its publishers;
//! - declared key ids match their keys: a publisher key declaring another key id;
//! - verified metadata bound to its trust root: a publishers list and a registry index
//!   verified against another root refused at acquisition, a registry index against a publishers
//!   list acquired under another root, an acquired registry index paired with a publishers list of
//!   another root, a rotated root keeping its id, and a publishers list whose signers were replaced
//!   or still reach the threshold;
//! - size of trust metadata is limited: a publishers list and a registry index over the limit and
//!   at it, and the size judged before anything else;
//! - signature of a list or an index comes before its content: a malformed publishers list, a
//!   malformed registry index and a document of another type, each with a bad signature, and a role
//!   that is not delegated.
//!
//! Every seeded key declares the key id computed from its public keys with the real `AwsLcSha256`.

// The fixtures compute key ids with `AwsLcSha256`, which wasm32 builds do not have.
#![cfg(not(target_arch = "wasm32"))]

mod acquired_registry_index_keeps_its_pin;
mod anti_rollback_of_metadata;
mod computed_key_id;
mod declared_key_ids_match_their_keys;
mod embedded_minimum_versions;
mod expired_metadata_refused_for_acquisition;
mod fake_clock;
mod fake_signature_algorithm;
mod moving_clock;
mod publishers_list;
mod publishers_list_payload;
mod registry_index_payload;
mod registry_index_pins_the_publishers_list;
mod revocation_by_removal;
mod signature_comes_before_the_content;
mod signed_envelope;
mod signing_key;
mod signing_key_set;
mod size_of_trust_metadata;
mod trusted_root;
mod unavailable_digest;
mod unknown_trust_metadata_members;
mod unreadable_seen_versions;
mod unwritable_seen_versions;
mod verified_metadata_bound_to_its_trust_root;
mod versions_seen_by_key;
