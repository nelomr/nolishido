// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The `SeenVersions` adapter cannot read or write its record.
#[derive(Debug, thiserror::Error)]
#[error("seen versions are unavailable")]
pub struct SeenVersionsUnavailable;
