// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Pack install scenarios, driven through `install` against the valid chain: the
//! Nolishido root as the only trust root, a publishers list listing the sample publisher and a
//! registry index listing the pack envelope with its id, version, size and hash, all acquired
//! through the trust gate; fake signature algorithms, seeded fake keys, the real `AwsLcSha256` and
//! the in-memory seen versions of the trust facade. Every pack derives from the sample pack
//! `tests/golden/sample_pack.json`, signed at test time by its listed publisher. Covered, one test
//! per scenario:
//! - frozen pack manifest: an unknown format version, another payload type, asset data that is
//!   not strict base64;
//! - unknown members refused: a member at the top level and inside `api`, a manifest and a
//!   `catalog` section given as JSON arrays, a section given as `null`;
//! - names unique in the manifest: a repeated asset name and a repeated language key;
//! - required sections: a pack without a disclaimer, and one with only the required sections;
//! - catalog checked with the pack: an empty catalog, an unknown catalog schema and too many values in
//!   the catalog, an earlier fault that keeps its code, as many values outside the catalog, and a catalog
//!   that cannot be read, alone, with an unknown schema and without a disclaimer;
//! - values of the manifest are limited: exactly the limit and one value more, and one value more with a
//!   later and with an earlier fault;
//! - ids and asset names of the manifest: a malformed id in each member, and a module id of the longest;
//! - version of the manifest: a version below and above its range, and the highest one;
//! - API hosts are host names: texts that are no host name, a host and a label at and over their limits,
//!   and an internationalised name;
//! - one API host: no host and two hosts, at install and at load, and a host written twice;
//! - the API host can be read: the host of the pack once installed and once loaded;
//! - name of a pack and legal text are safe to show: unsafe texts, and the longest ones;
//! - name and legal text in every declared language: a missing, an undeclared and a misspelled language;
//! - media types of assets: types that are not listed, and every listed one;
//! - rules of the members come after the catalog: an earlier fault with a malformed id, and a pack that
//!   breaks a rule at load;
//! - size limits: an envelope and an asset each of exactly the limit and of the limit plus one byte,
//!   and an oversized envelope that the registry index does not list;
//! - publisher signature and registry countersignature: the signed sample pack installed with its
//!   full id, version and review, a tampered pack, a pack signed by another publisher, a registry
//!   entry of another size or version, a manifest id other than the requested id, and a publishers
//!   list the registry index does not pin;
//! - revoked pack refused: a pack the registry index does not list;
//! - verification against a list of trust roots: a pack of another trust root, given only the
//!   Nolishido root;
//! - revocation by removal: a pack of a publisher the publishers list no longer holds;
//! - API hosts within the publisher's allowed hosts: a host the publisher does not allow;
//! - required modules must be built in: a module the build does not include, at install and at load, a
//!   load given no modules, a pack loaded with its module, and an earlier fault that keeps its code;
//! - anti-rollback of packs: a rolled-back version, an equal version, an installed version raising
//!   the floor, the version recorded only after every install check, unavailable seen versions, and
//!   the floor when every key of the publisher is replaced and when some are kept, and an install cut
//!   by the store that is tried again;
//! - packs of a third-party root are not reviewed by Nolishido (with the third-party root switch):
//!   a pack installed through an imported third-party root needs acceptance.
//! - installed pack runs offline: a pack installed with current metadata loads after that metadata
//!   has expired, when acquiring it again is refused;
//! - refused documents (through rotation, acquisition and install): root rotations, publishers lists,
//!   registry indexes and packs presented in every order, with the keys that sign the lists and the
//!   indexes replaced or kept;
//! - load path refuses on its own (through `verify_pack` alone): an envelope of another payload
//!   type, a manifest given as a JSON array, and an oversized envelope;
//! - catalog of a loaded pack: the sample pack, loaded with its record;
//! - name, legal text and modules of a loaded pack: the texts in each declared language and the modules
//!   each once, and a pack with no required module;
//! - loaded pack is the one recorded: a record of another hash, of another id and of another version,
//!   an envelope cut short, and a digest that cannot be computed;
//! - two loaded packs can be compared: the same bytes loaded twice, the same manifest signed by another key
//!   of its publisher, another version, and other content under the same id, version and key;
//! - install reports what to record: the publisher and the SHA-256 of the installed envelope;
//! - a pack keeps its publisher: a pack of another publisher, also below the highest version seen, an
//!   update from the recorded publisher, and with no publisher recorded an update, a version already
//!   seen, a lower one, a pack whose publisher replaced its keys, a version already seen of another
//!   publisher and a floor below the highest version seen.

// The fixtures compute key ids and pack hashes with `AwsLcSha256`, which wasm32 builds do not have.
#![cfg(not(target_arch = "wasm32"))]

mod acquired_chain;
mod anti_rollback_of_packs;
mod api_hosts_are_host_names;
mod api_hosts_within_the_publishers_allowed_hosts;
mod catalog_checked_with_the_pack;
mod computed_key_id;
mod edited_sample_pack;
mod fake_clock;
mod fake_signature_algorithm;
mod frozen_pack_manifest;
mod holder_of_trust;
mod ids_of_the_manifest;
mod install_of_a_signed_version;
mod install_reports_what_to_record;
mod installed_pack_runs_offline;
mod load_path_refuses_on_its_own;
mod loaded_pack_gives_its_texts;
mod loaded_pack_is_the_one_recorded;
mod media_types_of_assets;
mod names_and_legal_texts;
mod names_unique_in_the_manifest;
mod numbers_of_a_section_with_no_schema;
mod one_api_host;
mod other_root;
mod pack_keeps_its_publisher;
mod packs_of_a_third_party_root_are_not_reviewed_by_nolishido;
mod publisher_signature_and_registry_countersignature;
mod publishers_list_payload;
mod recorded_pack;
mod recording_seen_versions;
mod refused_documents_leave_no_trace;
mod registry_index_payload;
mod required_modules_must_be_built_in;
mod required_sections;
mod revocation_by_removal;
mod revoked_pack_refused;
mod rules_of_the_members_come_after_the_catalog;
mod sample_pack;
mod seen_versions_cut_after_a_write;
mod sha256_hex;
mod signed_envelope;
mod signing_key;
mod signing_key_set;
mod size_limits;
mod sized_pack;
mod texts_in_every_declared_language;
mod trusted_root;
mod two_loaded_packs_can_be_compared;
mod unknown_members_refused;
mod unreadable_seen_versions;
mod unwritable_seen_versions;
mod valid_chain;
mod values_of_the_manifest;
mod verification_against_a_list_of_trust_roots;
mod version_of_the_manifest;
mod versions_seen_of_the_sample_pack;
