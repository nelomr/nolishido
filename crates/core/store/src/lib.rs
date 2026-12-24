// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Encrypted SQLite file per module, with its migrations runner.

mod adapters;
mod domain;
mod ports;
mod store_error;

/// Compiles the examples of the README as documentation tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;

pub use adapters::{Store, StoreConnection};
pub use domain::{Migration, ModuleName};
pub use rusqlite;
pub use store_error::StoreError;
