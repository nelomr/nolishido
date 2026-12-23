// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_pack::{PreviewError, TypeInput};
use nolishido_trust::ModuleId;

use super::TextRefusal;

/// Why no plan was made. It holds nothing of a value, nor a name that the question type does not declare.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{}", self.code())]
#[non_exhaustive]
pub enum PlanRefusal {
    /// The pack requires a module that the engine lacks.
    #[non_exhaustive]
    Module {
        /// The module that is missing.
        module: ModuleId,
    },
    /// The guard refused a value.
    #[non_exhaustive]
    Text {
        /// The name of the input, as the question type declares it.
        input: String,
        /// Why the guard refused it.
        refusal: TextRefusal,
    },
    /// A value holds an invisible character, or white space other than U+0020.
    #[non_exhaustive]
    Hidden {
        /// The name of the input, as the question type declares it.
        input: String,
    },
    /// The question type and its values have no request. A value that is missing is always
    /// [`Missing`](Self::Missing), and never this one.
    Request(PreviewError),
    /// An input has no value: a required one, or the one that a given amount counts.
    #[non_exhaustive]
    Missing {
        /// The name of the input, as the question type declares it.
        input: String,
    },
    /// A check says that a value is not genuine.
    #[non_exhaustive]
    NotGenuine {
        /// The name of the input, as the question type declares it.
        input: String,
    },
}

impl PlanRefusal {
    /// The stable code of this refusal.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::Module { .. } => "Plan.Module",
            Self::Text { refusal, .. } => match refusal {
                TextRefusal::TooLong => "Input.TooLong",
                TextRefusal::Secret => "Input.Secret",
                TextRefusal::DirectionControl => "Input.DirectionControl",
            },
            Self::Hidden { .. } => "Input.Hidden",
            Self::Request(error) => error.code(),
            Self::Missing { .. } => "Input.Missing",
            Self::NotGenuine { .. } => "Input.NotGenuine",
        }
    }

    /// The name of the input that is missing or whose value was refused, as the question type declares it;
    /// nothing for any other refusal.
    #[must_use]
    pub fn input(&self) -> Option<&str> {
        match self {
            Self::Text { input, .. }
            | Self::Hidden { input }
            | Self::Missing { input }
            | Self::NotGenuine { input } => Some(input),
            Self::Request(error) => error.input(),
            Self::Module { .. } => None,
        }
    }

    /// The refusal of a value of `input` that is not genuine.
    pub(super) fn not_genuine(input: &TypeInput) -> Self {
        Self::NotGenuine {
            input: input.name().to_owned(),
        }
    }
}
