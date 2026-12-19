// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// Whether the store files of a trust domain already exist, set by the caller from the app data
/// directory.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilesExist {
    /// At least one file of the trust domain exists.
    Yes,
    /// No file of the trust domain exists.
    No,
}
