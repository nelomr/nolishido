// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use nolishido_vault::CipherFormatVersion;

/// The `SQLCipher` file format of the pinned engine.
const ENGINE_CIPHER_FORMAT: u16 = 4;

/// The cipher format version the store's engine reads and writes; the only one it opens.
pub(crate) fn engine_cipher_format() -> CipherFormatVersion {
    CipherFormatVersion::new(ENGINE_CIPHER_FORMAT)
}
