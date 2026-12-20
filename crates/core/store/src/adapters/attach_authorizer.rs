// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Open stage 10, the last: an authorizer that refuses `ATTACH` on the returned connection.

use rusqlite::Connection;
use rusqlite::ffi::SQLITE_ATTACH;
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};

use crate::StoreError;

/// Installs on `connection` an authorizer that denies `SQLITE_ATTACH` and allows every other
/// action; it runs after migrations, so their statements are not checked.
///
/// # Errors
///
/// [`StoreError::Sqlite`] with the engine's error code alone when the authorizer cannot be installed.
pub(crate) fn refuse_attach(connection: &mut Connection) -> Result<(), StoreError> {
    connection
        .authorizer(Some(authorize))
        .map_err(|error| StoreError::sqlite(&error))
}

/// Denies `SQLITE_ATTACH`, whether its file name is a literal (`Attach`) or an expression such as a
/// bound parameter, which the engine passes as no file name (`Unknown` with the attach code).
fn authorize(context: AuthContext<'_>) -> Authorization {
    match context.action {
        AuthAction::Attach { .. }
        | AuthAction::Unknown {
            code: SQLITE_ATTACH,
            ..
        } => Authorization::Deny,
        _ => Authorization::Allow,
    }
}
