// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "ATTACH refused", through `Store::open` with the real `Vault` over this area's
//! in-memory keychain. Covered: scenarios "ATTACH is refused on a store connection", "A migration that
//! attaches is refused" and "VACUUM and VACUUM INTO are refused".

mod a_migration_that_attaches_is_refused;
mod attach_is_refused_on_a_store_connection;
mod memory_keychain;
mod vacuum_and_vacuum_into_are_refused;
