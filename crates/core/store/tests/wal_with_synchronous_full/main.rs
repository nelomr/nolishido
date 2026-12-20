// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "WAL with synchronous FULL" (Q11, G48), through `Store::open` with the real
//! `Vault` over this area's in-memory keychain and the real `AwsLcRandomBytes` (G46). Covered:
//! scenario "Every module file uses WAL with synchronous FULL".

mod every_module_file_uses_wal_with_synchronous_full;
mod memory_keychain;
