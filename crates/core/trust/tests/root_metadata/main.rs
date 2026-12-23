// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Root metadata scenarios, verified through `verify_root` with fake signature algorithms, seeded
//! fake keys declaring key ids computed with the real `AwsLcSha256`, and rotated through
//! `VerifiedRoot::rotate`. Covered: root metadata lists roles (trusted root, the timestamp role
//! read, a role with fewer keys than its threshold, another payload type), unknown members,
//! non-object forms and `null` members refused in root metadata, root rotation N to N+1 (signed by
//! both key sets, only by the old root, only by the new root, skipping a version), declared key ids
//! match their keys (another key id declared), trust root id (one key, several keys in either
//! order), and the list of trust roots: verification given only the Nolishido root refusing a pack
//! of another root, a primary root missing a role or the timestamp role, and a build without the
//! third-party root switch; release and licence envelopes carry their payload type: accepted with
//! it, refused with another (the timestamp role too); third-party registry over HTTPS only:
//! `http://`, no scheme, no host and user information refused, an upper-case scheme accepted, and a
//! primary root with a registry location refused; with the third-party root switch:
//! root import with an out-of-band fingerprint (mismatch refused, match added, the key id of one of
//! several root keys refused), a third-party root without a registry location refused, and role
//! scoping: an imported third-party root scoped to `publishers` and `registry`, a third-party
//! root naming the `release`, `licence` or `timestamp` role refused at import, a release manifest,
//! licence token or timestamp signed by third-party keys refused, and a Nolishido root rotation
//! signed by third-party keys refused while a third-party root rotates itself; ids namespaced per
//! trust root: the same publisher id listed under the Nolishido root and an imported
//! third-party root, each list acquired against its own root, keeps its own keys and gets distinct
//! full ids. Trust root id read as text (upper-case hex and another length
//! refused, lowercase hex read as the id), the same root keys with another threshold taking another
//! trust root id (H-threshold), with the third-party root switch trust root ids listed once
//! (H-a/H-b: a re-import of a listed id and an import with the primary root's id refused), rotation
//! of a listed trust root (H-d: a primary root rotation replacing it and keeping its id, missing a
//! role or carrying a registry location refused, an unlisted id refused; with the third-party root
//! switch, a third-party root rotation replacing it and keeping its id, naming the `release` role
//! or without a registry location refused), and a registry location with a password-only user
//! information refused. Size of trust metadata is limited: root metadata over the limit refused as
//! the first root, as a rotation and, with the third-party root switch, as an import, and accepted
//! at the limit. Pack and key ids read as text: a computed key id and a pack id give the id they
//! hold.

// The fixtures compute key ids with `AwsLcSha256`, which wasm32 builds do not have.
#![cfg(not(target_arch = "wasm32"))]

mod computed_key_id;
mod computed_root_id;
mod declared_key_ids_match_their_keys;
mod fake_clock;
mod fake_signature_algorithm;
mod ids_namespaced_per_trust_root;
mod ids_read_as_text;
mod listed_trust_roots;
mod matching_fingerprint_scoped_to_publishers_and_registry;
mod primary_root_lists_every_role;
mod publishers_list_payload;
mod release_and_licence_envelopes_carry_their_payload_type;
mod root_import_with_out_of_band_fingerprint;
mod root_metadata_lists_roles;
mod root_payload;
mod root_rotation;
mod rotation_of_a_listed_third_party_root;
mod rotation_of_a_listed_trust_root;
mod signing_key;
mod size_of_root_metadata;
mod third_party_keys_never_rotate_the_nolishido_root;
mod third_party_keys_never_sign_a_licence_token;
mod third_party_keys_never_sign_a_release_manifest;
mod third_party_keys_never_sign_a_timestamp;
mod third_party_registry_location_required;
mod third_party_registry_over_https_only;
mod third_party_root_names_only_scoped_roles;
mod third_party_root_payload;
mod third_party_root_switch_compiled_out;
mod trust_root_id;
mod unknown_trust_metadata_members;
mod verification_against_a_list_of_trust_roots;
