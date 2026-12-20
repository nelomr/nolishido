// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "Store file unreadable without its key" (Q5), through `Store::open` with the
//! real `Vault` over this area's in-memory keychain and the real `AwsLcRandomBytes` (G46). Covered:
//! scenarios "File bytes hold no plaintext", "Wrong key cannot read the file" and "Missing master
//! key leaves the file untouched".

mod file_bytes_hold_no_plaintext;
mod master_key_item;
mod memory_keychain;
mod missing_master_key_leaves_the_file_untouched;
mod wrong_key_cannot_read_the_file;
