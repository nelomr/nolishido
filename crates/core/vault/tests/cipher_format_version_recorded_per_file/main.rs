// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Vault requirement "Cipher format version recorded per file" (Q4, G32, G30 S7), through `Vault`'s
//! public `KeyProvider` API with this area's in-memory keychain and the real `AwsLcRandomBytes` (no
//! `RandomBytes` fake: the trait is sealed, G30 H1). Covered: scenarios "Recorded format version is
//! read back", "Unrecorded file has no format version", "Recording a format version keeps the master
//! key", "Recording a format version without a master key is refused" and "Trust domain without a
//! master key has no format version".

mod memory_keychain;
mod recorded_format_version_is_read_back;
mod recording_a_format_version_keeps_the_master_key;
mod recording_a_format_version_without_a_master_key_is_refused;
mod trust_domain_without_a_master_key_has_no_format_version;
mod unrecorded_file_has_no_format_version;
