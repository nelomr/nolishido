// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Release manifest scenarios on signing, binding and expiry, driven through `verify_release`
//! against the Nolishido root as the primary root (fixtures copied from pack's install tests): fake signature algorithms, seeded fake keys, the real `AwsLcSha256` and a fake clock. Each
//! scenario starts from a valid pair (a manifest signed by the `release` keys and a fresh timestamp
//! signed by the `timestamp` keys that binds it) and changes only what it names. Covered, one test
//! per scenario:
//! - release manifest signed only by the primary root's release role: a manifest signed by the
//!   `registry` keys, a manifest envelope with no signature;
//! - timestamp format: a timestamp signed by the `release` keys;
//! - timestamp binds the manifest: a timestamp naming the hash of another manifest payload, a
//!   timestamp naming another version;
//! - expired release documents refused: a timestamp expiring at the current time, a manifest
//!   expired before it, a valid manifest with no timestamp found;
//! - version floor: a manifest older than the running version (or a running version that does not
//!   parse or carries a pre-release suffix), a manifest of the running version;
//! - every check confirms the release: the release of the running version and one without the running
//!   platform's target, both verified and no update; a release of the running version whose timestamp
//!   has expired or names another manifest; a release older than the running version, with no kept
//!   manifest and with an older one;
//! - newest verified release is a floor: a release older than the kept manifest or equal to it, an
//!   expired kept manifest, and one kept before a root rotation that replaces or keeps the `release`
//!   keys;
//! - target of the running platform: a manifest without the running platform's target;
//! - release manifest read from the update response: a response whose `release_manifest` is
//!   absent, `null` or the envelope's JSON text;
//! - updates trust only the primary root: a pair signed through another root;
//! - download checked against the manifest: a served artifact of the target's size with another
//!   SHA-256, a served artifact longer or shorter than the target's size, and a matching served
//!   artifact installed byte for byte;
//! - minisign signature checked on top: the verified update carries the verified manifest's
//!   minisign public key.
//!
//! The root chain scenarios run the update check after `walk_root_chain` over a fake release
//! source, or load the trust roots at start through `load_trust_roots` over a fake chain file,
//! with root metadata versions rotated through trust's `TrustRoots::rotate`:
//! - root rotation chain followed: a served root version 2 replacing the `release` keys, used for
//!   a manifest of its keys and refusing one of the version 1 key; a served root version 2 not
//!   signed by root 1 keys; one walk stops after 64 rotations;
//! - expired trusted root offers no update: an embedded root expired before or at the current time
//!   with no served root version 2, and repaired by a served fresh one;
//! - root chain kept with the embedded root as floor: a chain file holding root versions 2 and 3; a
//!   chain file whose root version 2 envelope was altered, that cannot be read, whose element is not
//!   standard base64, or whose valid root version 2 is followed by a version 3 that fails to
//!   verify; a served root version 4 that fails to verify after valid versions 2 and 3;
//! - update failures change nothing: a release location that does not answer.

mod computed_key_id;
mod download_checked_against_the_manifest;
mod every_check_confirms_the_release;
mod expired_release_documents_refused;
mod expired_trusted_root_offers_no_update;
mod fake_clock;
mod fake_release_source;
mod fake_root_chain_file;
mod fake_signature_algorithm;
mod minisign_signature_checked_on_top;
mod newest_verified_release_is_a_floor;
mod release_manifest_read_from_the_update_response;
mod release_manifest_signed_only_by_the_primary_roots_release_role;
mod release_pair;
mod release_payloads;
mod root_chain_kept_with_the_embedded_root_as_floor;
mod root_rotation_chain_followed;
mod sha256_hex;
mod signed_envelope;
mod signing_key;
mod signing_key_set;
mod target_of_the_running_platform;
mod timestamp_binds_the_manifest;
mod timestamp_format;
mod trusted_root;
mod update_check;
mod update_failures_change_nothing;
mod updates_trust_only_the_primary_root;
mod version_floor;
mod walked_update_check;
