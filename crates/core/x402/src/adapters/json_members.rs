// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The members of a JSON object, each kept as the text received.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::value::RawValue;

use crate::domain::X402Error;

/// The members of a JSON object by name. `null` is read as a member that is not there.
pub(super) struct JsonMembers<'a>(BTreeMap<String, &'a RawValue>);

impl<'a> JsonMembers<'a> {
    /// The members of the JSON object `text`; any other JSON value is refused.
    pub(super) fn of(text: &'a str) -> Result<Self, X402Error> {
        serde_json::from_str(text)
            .map(Self)
            .map_err(|_| X402Error::MemberRefused)
    }

    /// The member `name`, which has to be there and be a `T`.
    pub(super) fn required<T: Deserialize<'a>>(&self, name: &str) -> Result<T, X402Error> {
        self.optional(name)?.ok_or(X402Error::MemberRefused)
    }

    /// The member `name`, which has to be a `T` when it is there.
    pub(super) fn optional<T: Deserialize<'a>>(&self, name: &str) -> Result<Option<T>, X402Error> {
        self.0.get(name).map_or(Ok(None), |member| {
            serde_json::from_str(member.get()).map_err(|_| X402Error::MemberRefused)
        })
    }
}
