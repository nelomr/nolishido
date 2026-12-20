// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The open connection to one module file.

use rusqlite::Connection;

/// One open connection to a module's store file.
#[derive(Debug)]
pub struct StoreConnection {
    connection: Connection,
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
