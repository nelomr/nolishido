// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "Failed or newer migrations change nothing", through
//! `Store::open` with the real `Vault` over this area's in-memory keychain and the real
//! `AwsLcRandomBytes`. Covered: scenarios "Failing migration rolls back its step", "File
//! from a newer schema is refused" and, of the requirement "Refused file is not written", "File
//! from a newer schema keeps its bytes".

mod failing_migration_rolls_back_its_step;
mod file_from_a_newer_schema_is_refused;
mod file_from_a_newer_schema_keeps_its_bytes;
mod memory_keychain;
mod schema_reads;
