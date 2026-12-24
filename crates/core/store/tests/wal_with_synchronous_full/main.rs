// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "WAL with synchronous FULL", through `Store::open` with the real
//! `Vault` over this area's in-memory keychain and the real `AwsLcRandomBytes`. Covered:
//! scenarios "Every module file uses WAL with synchronous FULL" and "Every module file asks for a
//! full flush".

mod every_module_file_asks_for_a_full_flush;
mod every_module_file_uses_wal_with_synchronous_full;
mod memory_keychain;
