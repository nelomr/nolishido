// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The roots in force as the other parts of the app read them, apart from the lock of a walk.

use std::sync::{Arc, Mutex, PoisonError};

use crate::domain::VerifiedRoots;

#[cfg(test)]
mod tests;

/// The snapshot of the roots in force, locked only to read or replace it.
pub(super) struct PublishedRoots {
    current: Mutex<Arc<VerifiedRoots>>,
}

impl PublishedRoots {
    /// The snapshot that holds `roots`.
    pub(super) fn new(roots: VerifiedRoots) -> Self {
        Self {
            current: Mutex::new(Arc::new(roots)),
        }
    }

    /// The roots in force now.
    pub(super) fn current(&self) -> Arc<VerifiedRoots> {
        Arc::clone(&self.current.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Puts `roots` in force in the place of those of before.
    pub(super) fn replace(&self, roots: VerifiedRoots) {
        *self.current.lock().unwrap_or_else(PoisonError::into_inner) = Arc::new(roots);
    }
}
