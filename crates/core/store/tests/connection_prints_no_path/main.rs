// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "Connection prints no path", through `Store::open` with the real `Vault` over
//! this area's in-memory keychain and the real `AwsLcRandomBytes`. Covered: scenario "Printed
//! connection holds no path".

mod memory_keychain;
mod printed_connection_holds_no_path;
