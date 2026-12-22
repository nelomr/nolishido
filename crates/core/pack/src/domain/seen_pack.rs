// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_trust::Version;

/// What was seen of a pack: the highest version, whoever signed it, and the floor of its publisher's
/// current keys.
pub(crate) struct SeenPack {
    pub(crate) highest: Option<Version>,
    pub(crate) floor: Option<Version>,
}
