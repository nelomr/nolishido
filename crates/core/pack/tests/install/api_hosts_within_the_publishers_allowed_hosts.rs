// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "API hosts within the publisher's allowed hosts" (G47): every host the pack's API
//! section names must equal, as an exact string, one of its publisher's allowed API hosts.

use nolishido_pack::PackError;
use serde_json::json;

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::valid_chain::ValidChain;

#[test]
fn pack_naming_a_host_not_allowed_is_refused() {
    // The valid chain's sample publisher allows only `api.example.org`.
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("api".to_owned(), json!({ "hosts": ["other.example.net"] }));
    })
    .expect("the sample manifest is a JSON object");
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");

    let result = chain.install(&envelope);

    assert!(
        matches!(result, Err(PackError::ApiHostNotAllowed)),
        "expected ApiHostNotAllowed, got {result:?}"
    );
}
