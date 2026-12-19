// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Pack-authoring requirement "Signature check over raw bytes", through the public
//! `verify_signature` with an in-memory signature adapter that accepts every signature and records
//! each call, so a refusal can only come from the check itself.

mod accepting_signature_algorithm;
mod signature_check_over_raw_bytes;
