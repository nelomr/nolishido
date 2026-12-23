// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Required sections": a missing required section and absent optional sections, each
//! pack signed by the sample publisher and listed in the valid chain.

use nolishido_pack::{PackError, Section};
use serde_json::Value;

use crate::sample_pack::{sample_manifest, signed_pack};
use crate::valid_chain::ValidChain;

/// The members of a manifest that declares only the required sections.
const REQUIRED_MEMBERS: [&str; 8] = [
    "format_version",
    "id",
    "publisher",
    "version",
    "identity",
    "catalog",
    "api",
    "disclaimer",
];

#[test]
fn pack_without_a_disclaimer_is_refused() {
    let mut manifest = sample_manifest().expect("the sample manifest is a JSON object");
    manifest.remove("disclaimer");
    let envelope = signed_pack(&Value::Object(manifest).to_string());
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");

    let result = chain.install(&envelope);

    assert!(
        matches!(
            result,
            Err(PackError::MissingSection {
                section: Section::Disclaimer,
                ..
            })
        ),
        "expected MissingSection(Disclaimer), got {result:?}"
    );
}

#[test]
fn pack_without_optional_sections_is_accepted() {
    let mut manifest = sample_manifest().expect("the sample manifest is a JSON object");
    manifest.retain(|name, _| REQUIRED_MEMBERS.contains(&name.as_str()));
    let envelope = signed_pack(&Value::Object(manifest).to_string());
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");

    let result = chain.install(&envelope);

    assert!(
        result.is_ok(),
        "expected the install accepted, got {result:?}"
    );
}
