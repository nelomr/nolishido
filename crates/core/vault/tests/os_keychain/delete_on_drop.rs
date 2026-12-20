// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Cleanup of a test item on every exit path.

use keyring_core::Entry;

/// Deletes the item of its entry when dropped, pass or fail.
pub struct DeleteOnDrop(pub Entry);

impl Drop for DeleteOnDrop {
    fn drop(&mut self) {
        let _ = self.0.delete_credential();
    }
}
