// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// One schema migration of a module file; its position in the list is its schema version.
///
/// The store runs each migration inside its own transaction, so the SQL must not hold `BEGIN`,
/// `COMMIT` or `VACUUM`: the runner owns the transaction, and `VACUUM` cannot run inside one.
#[derive(Debug, Clone, Copy)]
pub struct Migration {
    /// The SQL the migration runs.
    pub sql: &'static str,
}
