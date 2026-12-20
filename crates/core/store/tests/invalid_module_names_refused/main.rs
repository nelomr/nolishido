// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "Invalid module names are refused" (Q11, G45): a module name is built with
//! `ModuleName::new` and opened with `Store::open`, with the real `Vault` over this area's in-memory
//! keychain and the real `AwsLcRandomBytes` (G46). Covered: scenarios "Invalid module name is
//! refused" and "Reserved module name is refused".

mod invalid_module_name_is_refused;
mod memory_keychain;
mod reserved_module_name_is_refused;
