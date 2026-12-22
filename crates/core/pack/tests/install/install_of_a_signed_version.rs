// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The install of a version of the sample pack signed by chosen keys, against a publishers list that
//! lists the sample publisher with chosen keys: a history of installs shares one seen-versions store.

use std::error::Error;

use nolishido_trust::{PublisherId, SeenVersions};
use serde_json::{Value, json};

use crate::acquired_chain::AcquiredChain;
use crate::publishers_list_payload::publishers_list_text_with_keys;
use crate::registry_index_payload::{ListedPack, registry_index_text};
use crate::sample_pack::{SAMPLE_PACK_ID, SAMPLE_PUBLISHER_ID, sample_manifest};
use crate::signed_envelope::{PACK_PAYLOAD_TYPE, signed_text_by};
use crate::signing_key_set::SigningKeySet;

/// Whether a scenario installs with the sample publisher recorded for the sample pack.
#[derive(Clone, Copy)]
pub enum Recorded {
    SamplePublisher,
    Nobody,
}

/// The code of the refusal, or `Ok` when accepted, of the sample pack at `version`, signed by a
/// threshold of `signers` and listed in the registry index, when the publishers list gives the sample
/// publisher the keys and threshold `listed`. The outer error is a fixture failure.
pub fn install_signed_version(
    seen: &dyn SeenVersions,
    listed: &SigningKeySet,
    signers: &SigningKeySet,
    version: u64,
    recorded: Recorded,
) -> Result<Result<(), String>, Box<dyn Error>> {
    let mut manifest = sample_manifest()?;
    manifest.insert("version".to_owned(), json!(version));
    let text = Value::Object(manifest).to_string();
    let envelope = signed_text_by(signers, PACK_PAYLOAD_TYPE, &text);
    let pack = ListedPack {
        id: SAMPLE_PACK_ID,
        version,
        envelope: &envelope,
    };
    let chain = AcquiredChain::nolishido(&publishers_list_text_with_keys(listed), |list_text| {
        registry_index_text(list_text, &pack)
    })?;
    let publisher = PublisherId::new(SAMPLE_PUBLISHER_ID.to_owned());
    let recorded = match recorded {
        Recorded::SamplePublisher => Some(&publisher),
        Recorded::Nobody => None,
    };
    Ok(chain
        .install_recorded(&envelope, seen, recorded)
        .map(|_| ())
        .map_err(|error| error.code()))
}
