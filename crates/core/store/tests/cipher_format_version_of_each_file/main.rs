// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "Cipher format version of each file" (Q1, Q4, B5, B7), through `Store::open`
//! with the real `Vault` over this area's in-memory keychain and the real `AwsLcRandomBytes` (G46).
//! Covered: scenarios "New file records its cipher format version" and "Unknown recorded format
//! version is refused".

mod memory_keychain;
mod new_file_records_its_cipher_format_version;
mod unknown_recorded_format_version_is_refused;
