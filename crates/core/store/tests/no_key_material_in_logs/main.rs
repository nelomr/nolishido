// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Store requirement "No key material in logs" (G60), through `Store::open` with the real `Vault`
//! over this area's in-memory keychain and the real `AwsLcRandomBytes`. Covered: scenario "Full flow
//! at trace level logs no key".

mod capturing_logger;
mod full_flow;
mod full_flow_at_trace_level_logs_no_key;
mod hex_bytes;
mod master_key_item;
mod memory_keychain;
mod needles;
mod stored_master_key;
