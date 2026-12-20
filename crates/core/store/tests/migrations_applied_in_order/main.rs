// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "Migrations applied in order" (Q11, G54 B5), through `Store::open` with the
//! real `Vault` over this area's in-memory keychain and the real `AwsLcRandomBytes` (G46). Covered:
//! scenarios "Pending migrations are applied in order" and "Applied migrations are not run again".

mod applied_migrations_are_not_run_again;
mod memory_keychain;
mod pending_migrations_are_applied_in_order;
mod ran_migrations;
