// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The open connection to one module file.

use std::fmt;

use rusqlite::Connection;

/// One open connection to a module's store file.
pub struct StoreConnection {
    connection: Connection,
}

/// Leaves out the connection, whose own `Debug` prints the path of the file.
impl fmt::Debug for StoreConnection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StoreConnection").finish_non_exhaustive()
    }
}

impl StoreConnection {
    /// Wraps `connection`.
    pub(crate) fn new(connection: Connection) -> Self {
        Self { connection }
    }

    /// The connection, for reads and statements that need no `&mut`.
    #[must_use]
    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    /// The connection, for transactions and hooks.
    #[must_use]
    pub fn connection_mut(&mut self) -> &mut Connection {
        &mut self.connection
    }
}
