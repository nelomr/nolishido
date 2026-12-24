// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! What two opens of one file at once do, through `Store::open` with the real `Vault` over this area's
//! in-memory keychain. Covered: scenarios "Two opens at once run each migration once" and "Open with
//! nothing to apply waits for nobody" of the store requirement "Migrations applied in order", and "File
//! that gets a newer schema during the open is refused" of "Failed or newer migrations change nothing".

mod file_that_gets_a_newer_schema_during_the_open_is_refused;
mod memory_keychain;
mod open_with_nothing_to_apply_waits_for_nobody;
mod other_open;
mod two_opens_at_once_run_each_migration_once;
