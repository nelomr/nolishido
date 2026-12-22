// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! An update response that is not JSON, or that is not found, gives no response to check.

use super::super::update_check_error::UpdateCheckError;
use super::update_response;
use crate::domain::{ReleaseSourceError, UpdaterError};
use crate::ports::ReleaseSource;

/// A release location that serves these bytes as its update response, or none, and nothing else.
struct ServedResponse(Option<&'static [u8]>);

impl ReleaseSource for ServedResponse {
    fn fetch(&self, path: &str) -> Result<Option<Vec<u8>>, ReleaseSourceError> {
        let served = self.0.filter(|_| path == "app/latest.json");
        Ok(served.map(<[u8]>::to_vec))
    }
}

#[test]
fn update_response_that_is_not_json_offers_nothing() {
    for (form, bytes) in [
        ("empty", b"".as_slice()),
        ("not JSON", b"<html>Maintenance</html>".as_slice()),
    ] {
        let result = update_response(&ServedResponse(Some(bytes)));

        assert!(
            matches!(result, Err(UpdateCheckError::ResponseMalformed)),
            "an update response that is {form} must fail the check, got {result:?}"
        );
    }
}

#[test]
fn update_response_that_is_not_found_offers_nothing() {
    let result = update_response(&ServedResponse(None));

    assert!(
        matches!(
            result,
            Err(UpdateCheckError::Refused(UpdaterError::ReleaseUnavailable))
        ),
        "an update response that is not found must fail the check, got {result:?}"
    );
}
