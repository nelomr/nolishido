// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The refused pragmas, each with the value that the tests give it.

/// Each refused pragma and its value, as it is written in SQL. `cipher_profile` is given `profile_path`
/// and `cipher_log` is given `log_path`; temporary directory paths hold no single quote, so neither needs
/// escaping.
///
/// The values are ones that the engine takes when nothing refuses them: `hexkey` and `hexrekey` fail by
/// themselves with a text that is not hexadecimal. `cipher_default_plaintext_header_size` stays the last:
/// it is of the whole process, and once it is set no file that exists opens again.
pub fn refused_pragmas(profile_path: &str, log_path: &str) -> [(&'static str, String); 16] {
    [
        ("temp_store", "FILE".to_owned()),
        ("cipher_profile", format!("'{profile_path}'")),
        ("cipher_log", format!("'{log_path}'")),
        ("key", "'another key'".to_owned()),
        ("rekey", "'another key'".to_owned()),
        ("hexkey", "'aabb'".to_owned()),
        ("hexrekey", "'aabb'".to_owned()),
        ("textkey", "'another key'".to_owned()),
        ("textrekey", "'another key'".to_owned()),
        ("cipher", "'aes-256-cbc'".to_owned()),
        ("rekey_cipher", "'aes-256-cbc'".to_owned()),
        ("kdf_iter", "1000".to_owned()),
        ("fast_kdf_iter", "3".to_owned()),
        ("rekey_kdf_iter", "1000".to_owned()),
        ("cipher_plaintext_header_size", "32".to_owned()),
        ("cipher_default_plaintext_header_size", "32".to_owned()),
    ]
}
