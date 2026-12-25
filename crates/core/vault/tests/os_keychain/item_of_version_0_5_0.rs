// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! An item written in the OS keychain as version 0.5.0 of the vault writes it.

use std::error::Error;

/// Writes `bytes` as the item of `service` and `account` with the call that version 0.5.0 ended in.
#[cfg(target_os = "macos")]
pub fn write_item_of_0_5_0(
    service: &str,
    account: &str,
    bytes: &[u8],
) -> Result<(), Box<dyn Error>> {
    use security_framework::os::macos::keychain::{SecKeychain, SecPreferencesDomain};

    SecKeychain::default_for_domain(SecPreferencesDomain::User)?
        .set_generic_password(service, account, bytes)?;
    Ok(())
}

/// Writes `bytes` as the item of `service` and `account` with the adapter, whose code for Windows is that
/// of version 0.5.0.
#[cfg(windows)]
pub fn write_item_of_0_5_0(
    service: &str,
    account: &str,
    bytes: &[u8],
) -> Result<(), Box<dyn Error>> {
    use nolishido_vault::{KeychainStore, OsKeychain, SecretDocument};
    use zeroize::Zeroizing;

    let document = SecretDocument::new(Zeroizing::new(bytes.to_vec()));
    OsKeychain::new().write(service, account, &document)?;
    Ok(())
}
