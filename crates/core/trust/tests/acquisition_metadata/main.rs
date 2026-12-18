// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Publishers list and registry index scenarios, verified through `verify_publishers_list` and
//! `verify_registry_index` against a trusted root from `verify_root`, with fake signature
//! algorithms, seeded fake keys and the real `AwsLcSha256` for the pin. Covered: the publishers
//! list (accepted, signed by another role, a root without the role, another payload type, a
//! repeated publisher id, a publisher with fewer keys than its threshold), the registry index pin
//! (accepted, another list version, a different hash, a root without the role, another payload
//! type, a repeated pack id), unknown members and non-object forms refused in both, and the
//! publishers-list lookup of a removed publisher. The acquisition gate is driven with a fake
//! clock: expired root metadata, registry index and publishers list refused.

#[cfg(not(target_arch = "wasm32"))]
mod anti_rollback_of_metadata;
#[cfg(not(target_arch = "wasm32"))]
mod embedded_minimum_versions;
#[cfg(not(target_arch = "wasm32"))]
mod expired_metadata_refused_for_acquisition;
#[cfg(not(target_arch = "wasm32"))]
mod fake_clock;
mod fake_signature_algorithm;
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
mod unknown_trust_metadata_members;
#[cfg(not(target_arch = "wasm32"))]
mod unreadable_seen_versions;
