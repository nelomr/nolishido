// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Install reports what to record": an accepted install gives the app everything it
//! needs to know the pack again.

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::recorded_pack::sample_record;
use crate::sample_pack::SAMPLE_PUBLISHER_ID;
use crate::valid_chain::ValidChain;

#[test]
fn publisher_and_hash_of_an_installed_pack() {
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");
    let record = sample_record(&envelope).expect("the SHA-256 of the envelope is available");

    let installed = chain
        .install(&envelope)
        .expect("expected the install accepted");

    assert_eq!(
        (installed.publisher().as_str(), installed.sha256()),
        (SAMPLE_PUBLISHER_ID, record.sha256),
        "the publisher the manifest names and the SHA-256 of the envelope"
    );
}
