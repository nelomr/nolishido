// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The open connection to one module file.

use std::fmt;

use rusqlite::Connection;

/// One open connection to a module's store file.
///
/// It refuses `ATTACH`, `VACUUM` and `VACUUM INTO`. It also refuses, when they are given a value, the
/// pragmas that could write in clear or change the key: `temp_store`, those whose name begins with
/// `cipher_`, and the others of `SQLCipher` for the key, such as `key`, `rekey` and `kdf_iter`.
/// `PRAGMA user_version` is the store's.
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

    /// The connection, for reads and statements that need no `&mut`. Its own `Debug` prints the path of
    /// the file.
    #[must_use]
    pub fn connection(&self) -> &Connection {
        &self.connection
    }

    /// The connection, for transactions and hooks. Setting another authorizer, or none, takes away
    /// all that a [`StoreConnection`] refuses.
    #[must_use]
    pub fn connection_mut(&mut self) -> &mut Connection {
        &mut self.connection
    }
}
