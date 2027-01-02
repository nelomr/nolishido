// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Adapters: the pack wire format and the install assembly calling the trust facade.

mod catalog_json;
mod catalog_members;
mod later_members;
mod manifest_json;
mod number_object;
mod pack_installation;
mod pack_validation;
mod pack_verification;
mod present_member;
mod publisher_peek;
mod response_json;
mod seen_pack_versions;
mod unique_name_map;
mod value_count;
#[cfg(all(target_arch = "wasm32", feature = "wasm-exports"))]
mod wasm_exports;
#[cfg(all(target_arch = "wasm32", feature = "wasm-exports"))]
mod wasm_preview_exports;

pub use catalog_json::parse_catalog;
pub use pack_installation::install;
pub use pack_validation::{PublisherKeyPair, validate_pack};
pub use pack_verification::verify_pack;
pub use response_json::{readable_response, render_answer};
