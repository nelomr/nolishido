// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// Whether a payment went with a request. Whoever sends the request knows it: no pack and no reply can say
/// another cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Cost {
    /// The request goes with no payment, so nothing is charged.
    NoCharge,
    /// A payment left with the request, or may have. Not that it was taken, nor how much it was.
    PaymentSent,
}
