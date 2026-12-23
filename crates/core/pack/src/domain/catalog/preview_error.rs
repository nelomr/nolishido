// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// Why an answer was not rendered, a response not given as readable text, the fields of a question type not
/// listed, or a request not built. It holds nothing of the response, and of the inputs only the name the question type declares.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{}", self.code())]
#[non_exhaustive]
pub enum PreviewError {
    /// The catalog has no question type with the id asked for.
    UnknownType,
    /// The question type only shows its routes, and answers nothing.
    ListedOnly,
    /// The response cannot be read, or repeats a name in an object.
    Response,
    /// The response holds too many values, the answer prints too many values or bytes, or the readable text
    /// of the response has too many bytes.
    Limit,
    /// A required input was not given.
    #[non_exhaustive]
    InputMissing {
        /// The name of the input, as the question type declares it.
        input: String,
    },
    /// A name was given that is not one of the inputs of the question type.
    InputUnknown,
    /// The value given for an input does not fit it.
    #[non_exhaustive]
    InputValue {
        /// The name of the input, as the question type declares it.
        input: String,
    },
}

impl PreviewError {
    /// The stable code of this refusal: `Preview.` or `Input.` followed by the name of its fault.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownType => "Preview.UnknownType",
            Self::ListedOnly => "Preview.ListedOnly",
            Self::Response => "Preview.Response",
            Self::Limit => "Preview.Limit",
            Self::InputMissing { .. } => "Input.Missing",
            Self::InputUnknown => "Input.Unknown",
            Self::InputValue { .. } => "Input.Value",
        }
    }

    /// The name of the input that is missing or whose value does not fit, as the question type declares
    /// it; nothing for any other refusal.
    #[must_use]
    pub fn input(&self) -> Option<&str> {
        match self {
            Self::InputMissing { input } | Self::InputValue { input } => Some(input),
            _ => None,
        }
    }
}
