// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The sample pack with the manifest members a scenario changes, signed by the sample publisher.

use serde_json::{Map, Value};

use crate::sample_pack::{sample_manifest, signed_pack};

/// The sample pack whose manifest members are changed by `edit`, signed by the sample publisher.
pub fn signed_sample_pack_with(
    edit: impl FnOnce(&mut Map<String, Value>),
) -> Result<String, serde_json::Error> {
    let mut manifest = sample_manifest()?;
    edit(&mut manifest);
    Ok(signed_pack(&Value::Object(manifest).to_string()))
}
