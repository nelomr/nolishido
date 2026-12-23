// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::ApiHost;

/// The one request of a [`Plan`](crate::Plan), which the plan showed: a `GET` with no body.
///
/// Its `Debug` says its type alone. It cannot be copied: whoever sends it takes it, and others can look at
/// it.
///
/// ```
/// use nolishido_engine::PlannedRequest;
///
/// fn address_of(request: &PlannedRequest) -> &str {
///     request.address()
/// }
/// ```
///
/// This does not compile:
///
/// ```compile_fail,E0599
/// use nolishido_engine::PlannedRequest;
///
/// fn two_of(request: PlannedRequest) -> [PlannedRequest; 2] {
///     [request.clone(), request]
/// }
/// ```
#[must_use]
pub struct PlannedRequest {
    address: String,
    host: ApiHost,
}

impl PlannedRequest {
    /// The request to `address`, whose host is `host`.
    pub(super) fn new(address: String, host: ApiHost) -> Self {
        Self { address, host }
    }

    /// The full address to ask, with its host.
    #[must_use]
    pub fn address(&self) -> &str {
        &self.address
    }

    /// The host of the address: the only one that the request may go to.
    #[must_use]
    pub fn host(&self) -> &ApiHost {
        &self.host
    }
}

impl std::fmt::Debug for PlannedRequest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PlannedRequest")
            .finish_non_exhaustive()
    }
}
