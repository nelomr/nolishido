// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "One encrypted file per module" (G45, Q5), through `Store::open` with the real
//! `Vault` over this area's in-memory keychain and the real `AwsLcRandomBytes` (G46). Covered:
//! scenarios "Module file is created under its own name", "Reopening a module file returns its
//! data", "A second trust domain's first open creates its master key", "A lost item with another
//! module's file is refused" (G49 item 1) and "An unlistable trust domain directory is refused"
//! (G53).

mod a_lost_item_with_another_modules_file_is_refused;
mod a_second_trust_domains_first_open_creates_its_master_key;
mod an_unlistable_trust_domain_directory_is_refused;
mod directory_entries;
mod memory_keychain;
mod module_file_is_created_under_its_own_name;
mod reopening_a_module_file_returns_its_data;
