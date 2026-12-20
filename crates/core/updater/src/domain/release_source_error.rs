// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The `ReleaseSource` adapter could not fetch a path (anything but not found).
#[derive(Debug, thiserror::Error)]
#[error("release source is unavailable")]
pub struct ReleaseSourceError;
