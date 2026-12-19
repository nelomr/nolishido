// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Adapters: the pack wire format and the install assembly calling the trust facade.

mod manifest_json;
mod pack_installation;
mod pack_verification;
mod publisher_peek;
mod unique_name_map;

pub use pack_installation::install;
pub use pack_verification::verify_pack;
