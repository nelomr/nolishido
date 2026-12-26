// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Anti-corruption parsers of the release formats and the entry functions over the ports.

mod dialog_update_prompt;
mod file_root_chain_file;
mod file_update_record;
mod limited_http_client;
#[cfg(test)]
mod loopback_server;
mod primary_root_rotation;
mod release_check;
mod release_manifest_extraction;
mod release_manifest_json;
mod release_verification;
mod replaced_file;
mod reqwest_release_source;
mod root_chain_json;
mod root_chain_loading;
mod root_chain_walk;
mod tauri_glue;
mod timestamp_json;
mod unique_name_map;
mod update_record_json;

pub use release_check::ReleaseCheck;
pub use release_verification::verify_release;
pub use root_chain_loading::load_trust_roots;
pub use root_chain_walk::walk_root_chain;
pub use tauri_glue::{RootChain, UpdaterConfig, init};
