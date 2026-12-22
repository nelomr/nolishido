// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// Why an answer was not rendered, or the fields of a question type not listed. It holds nothing of the
/// response.
#[derive(Debug, thiserror::Error)]
#[error("{}", self.code())]
#[non_exhaustive]
pub enum PreviewError {
    /// The catalog has no question type with the id asked for.
    UnknownType,
    /// The question type only shows its routes, and answers nothing.
    ListedOnly,
    /// The response cannot be read, or repeats a name in an object.
    Response,
    /// The response holds too many values, or the answer prints too many values or bytes.
    Limit,
}

impl PreviewError {
    /// The stable code of this refusal: `Preview.` followed by the name of its fault.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownType => "Preview.UnknownType",
            Self::ListedOnly => "Preview.ListedOnly",
            Self::Response => "Preview.Response",
            Self::Limit => "Preview.Limit",
        }
    }
}
