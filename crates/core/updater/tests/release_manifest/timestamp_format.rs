// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Timestamp format", its parse-stage scenario.

use nolishido_updater::{TimestampDocument, UpdaterError};
use serde_json::json;

const MANIFEST_SHA256_HEX: &str =
    "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f";
const EXPIRES_AT: u64 = 1_767_830_400;

#[test]
fn timestamp_with_an_unknown_member_is_refused() {
    let payload = json!({
        "manifest_sha256": MANIFEST_SHA256_HEX,
        "version": "0.4.0",
        "expires_at": EXPIRES_AT,
        "comment": "not defined by the format",
    })
    .to_string();

    let result = TimestampDocument::parse(payload.as_bytes()).map(|_| "read");

    assert!(
        matches!(result, Err(UpdaterError::TimestampMalformed)),
        "expected TimestampMalformed, got {result:?}"
    );
}
