// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "ATTACH refused" (G47), through `Store::open` with the real `Vault` over this
//! area's in-memory keychain and the real `AwsLcRandomBytes` (G46). Covered: scenario "ATTACH is
//! refused on a store connection".

mod attach_is_refused_on_a_store_connection;
mod memory_keychain;
