// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A fake `RootChainFile` (an in-memory fake of the port): the chain file in
//! memory, in the format of the root chain (a JSON array of the standard padded
//! base64 of each envelope's JSON bytes) or with its envelopes in another base64 encoding, or a
//! file that cannot be read.

use std::cell::RefCell;

use base64::Engine as _;
use base64::engine::GeneralPurpose;
use base64::engine::general_purpose::STANDARD;
use nolishido_updater::{RootChainFile, RootChainFileError};
use serde_json::{Value, json};

/// A root chain file of the scenarios.
pub enum FakeRootChainFile {
    /// The file's bytes, `None` when there is no file.
    Holding(RefCell<Option<Vec<u8>>>),
    /// A file whose read fails.
    Unreadable,
}

impl FakeRootChainFile {
    /// A chain file holding `envelopes`, in order.
    pub fn holding(envelopes: &[Value]) -> Self {
        Self::holding_encoded(envelopes, &STANDARD)
    }

    /// A chain file holding `envelopes`, in order, each encoded with `encoding` instead of the
    /// standard padded base64.
    pub fn holding_encoded(envelopes: &[Value], encoding: &GeneralPurpose) -> Self {
        let entries: Vec<String> = envelopes
            .iter()
            .map(|envelope| encoding.encode(envelope.to_string()))
            .collect();
        Self::Holding(RefCell::new(Some(json!(entries).to_string().into_bytes())))
    }
}

impl RootChainFile for FakeRootChainFile {
    fn read(&self) -> Result<Option<Vec<u8>>, RootChainFileError> {
        match self {
            Self::Holding(bytes) => Ok(bytes.borrow().clone()),
            Self::Unreadable => Err(RootChainFileError),
        }
    }

    fn replace(&self, bytes: &[u8]) -> Result<(), RootChainFileError> {
        match self {
            Self::Holding(held) => {
                *held.borrow_mut() = Some(bytes.to_vec());
                Ok(())
            }
            Self::Unreadable => Err(RootChainFileError),
        }
    }
}
