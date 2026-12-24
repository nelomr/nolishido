// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Open stage 11: the authorizer of the connection, which refuses `ATTACH` and the pragmas that could write
//! in clear or change the key, in the migrations and on the returned connection.

use rusqlite::Connection;
use rusqlite::ffi::SQLITE_ATTACH;
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};

use crate::StoreError;

/// The start of the name of most pragmas that `SQLCipher` adds. One that a later version adds is refused too.
const CIPHER_PREFIX: &str = "cipher_";

/// The refused pragmas with another name: `temp_store`, which can move temporary tables to a file in
/// clear, and those of `SQLCipher` for the key, the cipher and how the key is derived.
const REFUSED_PRAGMAS: [&str; 12] = [
    "temp_store",
    "key",
    "rekey",
    "hexkey",
    "hexrekey",
    "textkey",
    "textrekey",
    "cipher",
    "rekey_cipher",
    "kdf_iter",
    "fast_kdf_iter",
    "rekey_kdf_iter",
];

/// Installs the authorizer on `connection`. It runs before the migrations, so that it holds for them too.
///
/// # Errors
///
/// [`StoreError::Sqlite`] with the engine's error code alone when the authorizer cannot be installed.
pub(crate) fn install_authorizer(connection: &mut Connection) -> Result<(), StoreError> {
    connection
        .authorizer(Some(authorize))
        .map_err(|error| StoreError::sqlite(&error))
}

/// Denies `SQLITE_ATTACH`, whether its file name is a literal (`Attach`) or an expression such as a
/// bound parameter, which the engine passes as no file name (`Unknown` with the attach code). Denies a
/// refused pragma that is given a value; with none it is allowed, since it changes nothing.
fn authorize(context: AuthContext<'_>) -> Authorization {
    match context.action {
        AuthAction::Attach { .. }
        | AuthAction::Unknown {
            code: SQLITE_ATTACH,
            ..
        } => Authorization::Deny,
        AuthAction::Pragma {
            pragma_name,
            pragma_value: Some(_),
        } if is_refused_pragma(pragma_name) => Authorization::Deny,
        _ => Authorization::Allow,
    }
}

/// Whether `name` is one of the refused pragmas. The engine passes it as it was written, and reads it
/// without regard to case.
fn is_refused_pragma(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.starts_with(CIPHER_PREFIX) || REFUSED_PRAGMAS.contains(&name.as_str())
}
