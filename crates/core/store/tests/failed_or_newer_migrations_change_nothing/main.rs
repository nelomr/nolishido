// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "Failed or newer migrations change nothing" (Q11, G54 B4, B5), through
//! `Store::open` with the real `Vault` over this area's in-memory keychain and the real
//! `AwsLcRandomBytes` (G46). Covered: scenarios "Failing migration rolls back its step" and "File
//! from a newer schema is refused".

mod failing_migration_rolls_back_its_step;
mod file_from_a_newer_schema_is_refused;
mod memory_keychain;
mod schema_reads;
