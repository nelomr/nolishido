// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Signed-envelope scenarios, verified through `verify_envelope` with the fake signature
//! algorithms, one role key and threshold 1.

mod dsse_pae;
mod envelope_shape;
mod fake_signature_algorithm;
mod one_key_role;
mod signatures_cover_type_and_payload;
mod unknown_envelope_members;
