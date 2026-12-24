// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "Pragmas that write in clear or change the key refused", through `Store::open`
//! with the real `Vault` over this area's in-memory keychain and the real `AwsLcRandomBytes`. Covered:
//! scenarios "A migration that gives a value to a refused pragma is refused" and "A refused pragma
//! fails on a store connection".
//!
//! Some of these pragmas, when they are not refused, change the whole process. A failure of one test is
//! then sure to say nothing of the other only with `cargo nextest`, which gives each its own process.

mod a_migration_that_gives_a_value_to_a_refused_pragma_is_refused;
mod a_refused_pragma_fails_on_a_store_connection;
mod memory_keychain;
mod refused_pragmas;
