// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Publishers list, registry index and acquisition gate scenarios (group 6), verified through
//! `verify_publishers_list` and `verify_registry_index` against a trusted root from `verify_root`,
//! with fake signature algorithms, seeded fake keys and the real `AwsLcSha256` for the pin; the
//! gate is driven through `acquire` with fake clocks and in-memory or failing seen versions.
//! Covered, one test per scenario:
//! - publishers list: accepted, signed by another role, a root without the role, another payload
//!   type, a repeated publisher id, a publisher with fewer keys than its threshold;
//! - registry index pinning the acquired publishers list (R12): accepted, another list version, a
//!   different hash, a root without the role, another payload type, a repeated pack id, a
//!   malformed hash (R9), an unavailable digest (R6), and the acquired index's pack lookup;
//! - acquired registry index keeps its pin: paired with another publishers list (R12);
//! - unknown members and non-object forms refused in the publishers list and the registry index;
//! - expired metadata refused for acquisition: root metadata, registry index, publishers list, and
//!   expiry judged at the update start time (R8);
//! - anti-rollback of metadata: rolled-back publishers list and registry index, an equal version,
//!   the record only after every gate check, unreadable and unwritable seen versions, an acquired
//!   version raising the floor (R6), and a lower record leaving the highest seen unchanged;
//! - embedded minimum versions: a fresh install below the publishers list and the registry index
//!   minimum;
//! - revocation by removal: a removed publisher looked up in the verified list, and the acquired
//!   list looking up its publishers (R7).

#[cfg(not(target_arch = "wasm32"))]
mod acquired_registry_index_keeps_its_pin;
#[cfg(not(target_arch = "wasm32"))]
mod anti_rollback_of_metadata;
#[cfg(not(target_arch = "wasm32"))]
mod embedded_minimum_versions;
#[cfg(not(target_arch = "wasm32"))]
mod expired_metadata_refused_for_acquisition;
mod fake_clock;
mod fake_signature_algorithm;
#[cfg(not(target_arch = "wasm32"))]
mod moving_clock;
mod publishers_list;
mod publishers_list_payload;
#[cfg(not(target_arch = "wasm32"))]
mod registry_index_payload;
#[cfg(not(target_arch = "wasm32"))]
mod registry_index_pins_the_publishers_list;
mod revocation_by_removal;
mod signed_envelope;
mod signing_key;
mod signing_key_set;
mod trusted_root;
#[cfg(not(target_arch = "wasm32"))]
mod unavailable_digest;
#[cfg(not(target_arch = "wasm32"))]
mod unknown_trust_metadata_members;
#[cfg(not(target_arch = "wasm32"))]
mod unreadable_seen_versions;
#[cfg(not(target_arch = "wasm32"))]
mod unwritable_seen_versions;
