// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Required modules must be built in" (G48): every module the pack's Required modules
//! section names must be, by exact id, one of the built-in modules the caller passes to install.

use nolishido_pack::PackError;
use serde_json::json;

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::valid_chain::ValidChain;

#[test]
fn pack_requiring_a_missing_module_is_refused() {
    // The valid chain's install has only the sample module built in.
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("required_modules".to_owned(), json!(["missing-module"]));
    })
    .expect("the sample manifest is a JSON object");
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");

    let result = chain.install(&envelope);

    assert!(
        matches!(result, Err(PackError::ModuleNotBuiltIn)),
        "expected ModuleNotBuiltIn, got {result:?}"
    );
}
