// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use super::{FileId, TrustDomainId};

/// The fixed prefix of every file key's HKDF info, versioned so a new derivation gets a new prefix.
const PREFIX: &[u8] = b"nolishido-store-file-key/v1/";

/// The HKDF info of the key of `file` of `domain`: `nolishido-store-file-key/v1/<domain>/<file>`.
pub(crate) fn file_key_info(domain: &TrustDomainId, file: &FileId) -> Vec<u8> {
    let domain = domain.as_str().as_bytes();
    let file = file.as_str().as_bytes();
    let mut info = Vec::with_capacity(PREFIX.len() + domain.len() + 1 + file.len());
    info.extend_from_slice(PREFIX);
    info.extend_from_slice(domain);
    info.push(b'/');
    info.extend_from_slice(file);
    info
}
