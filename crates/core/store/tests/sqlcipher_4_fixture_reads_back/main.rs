// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "`SQLCipher` 4.x fixture opens" (Q1, Q10, G46, G56), through `Store::open` with
//! the real `Vault` over this area's in-memory keychain and the real `AwsLcRandomBytes`. Covered:
//! scenario "The 4.x fixture reads back its rows".

mod memory_keychain;
mod the_4x_fixture_reads_back_its_rows;
