// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The API hosts and required modules of a pack version, built from plain names.

use std::collections::BTreeSet;

use nolishido_trust::{ApiHost, ModuleId};

/// The API hosts named by `names`.
pub fn api_hosts(names: &[&str]) -> BTreeSet<ApiHost> {
    names
        .iter()
        .map(|name| ApiHost::new((*name).to_owned()))
        .collect()
}

/// The required modules named by `names`.
pub fn modules(names: &[&str]) -> BTreeSet<ModuleId> {
    names
        .iter()
        .map(|name| ModuleId::new((*name).to_owned()))
        .collect()
}
