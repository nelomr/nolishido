// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Adapters of the ports: native crypto, host crypto and in-memory records.

mod envelope_json;
mod envelope_verification;

pub use envelope_verification::verify_envelope;
