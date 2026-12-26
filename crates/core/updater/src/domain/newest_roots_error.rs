// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::TrustError;

/// Why it is not known which roots are the newest. What was verified before the failure stays in
/// force.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum NewestRootsError {
    /// A version could not be fetched, or more are left than one walk takes. Ask again later.
    #[error("newest roots not known: the next root version is unavailable")]
    Unavailable,
    /// The next version is published and was refused.
    #[error("newest roots not known: the next root version was refused")]
    NextRootRefused(#[source] TrustError),
    /// An earlier walk or check stopped halfway. It lasts until the app starts again.
    #[error("newest roots not known: an earlier walk stopped halfway")]
    TrustUnavailable,
}
