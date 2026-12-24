// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "New file can give its room back", through `Store::open` with the real
//! `Vault` over this area's in-memory keychain and the real `AwsLcRandomBytes`. Covered:
//! scenarios "Room given back when the module asks" and "File made before".

mod file_made_before;
mod master_key_item;
mod memory_keychain;
mod room_given_back_when_the_module_asks;
