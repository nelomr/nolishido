// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Adapters: the store facade, its open stages and the connection it returns.

mod cipher_format_check;
mod cipher_format_record;
mod connection_authorizer;
mod files_exist_check;
mod key_check;
mod key_pragma;
mod module_file_open;
mod room_to_give_back;
mod schema_migrations;
mod store;
mod store_connection;
mod trust_domain_directory;
mod wal_journal;

pub use store::Store;
pub use store_connection::StoreConnection;
