// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A fake `ReleaseSource` (CLAUDE.md section 6, in-memory fakes for ports): a release location
//! that serves fixed bytes at fixed paths and answers not found for every other path, or one that
//! does not answer.

use std::collections::HashMap;

use nolishido_updater::{ReleaseSource, ReleaseSourceError};
use serde_json::Value;

/// A release location of the scenarios.
pub enum FakeReleaseSource {
    /// Serves the bytes of each path it holds; any other path is not found.
    Serving(HashMap<String, Vec<u8>>),
    /// Answers no path.
    Unreachable,
}

impl FakeReleaseSource {
    /// A release location serving the JSON bytes of each envelope at its path.
    pub fn serving(files: &[(&str, &Value)]) -> Self {
        Self::Serving(
            files
                .iter()
                .map(|(path, envelope)| ((*path).to_owned(), envelope.to_string().into_bytes()))
                .collect(),
        )
    }
}

impl ReleaseSource for FakeReleaseSource {
    fn fetch(&self, path: &str) -> Result<Option<Vec<u8>>, ReleaseSourceError> {
        match self {
            Self::Serving(files) => Ok(files.get(path).cloned()),
            Self::Unreachable => Err(ReleaseSourceError),
        }
    }
}
