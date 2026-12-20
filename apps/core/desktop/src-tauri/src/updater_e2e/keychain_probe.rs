// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The keychain probe plugin: at setup it writes its item under the app's identifier when the item
//! is absent, and reads it back when it is present, so an updated app proves it reads the item the
//! previous version wrote.

use std::fmt;

use nolishido_vault::{KeychainStore, OsKeychain, SecretDocument};
use tauri::Runtime;
use tauri::plugin::{Builder, TauriPlugin};

use super::HarnessError;

/// The probe item's account under the app's identifier.
const PROBE_ACCOUNT: &str = "updater-e2e-keychain-probe";

/// The probe item's fixed bytes; not a secret.
const PROBE_BYTES: &[u8] = b"updater-e2e-keychain-probe";

/// What the probe did with its item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProbeOutcome {
    /// The item was absent and is now written.
    Written,
    /// The item was present and read back with the probe's bytes.
    Read,
}

impl fmt::Display for ProbeOutcome {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Written => "written",
            Self::Read => "read",
        })
    }
}

/// The keychain probe plugin; it exposes no command.
pub(super) fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("keychain-probe")
        .setup(|app, _api| {
            let outcome = probe(&OsKeychain::new(), &app.config().identifier)?;
            log::info!("keychain probe: item {outcome}");
            Ok(())
        })
        .build()
}

/// Writes the probe item under `service` when absent, reads it when present.
fn probe(keychain: &dyn KeychainStore, service: &str) -> Result<ProbeOutcome, HarnessError> {
    match keychain.read(service, PROBE_ACCOUNT)? {
        None => {
            let document = SecretDocument::new(PROBE_BYTES.to_vec().into());
            keychain.write(service, PROBE_ACCOUNT, &document)?;
            Ok(ProbeOutcome::Written)
        }
        Some(document) if document.bytes() == PROBE_BYTES => Ok(ProbeOutcome::Read),
        Some(_) => Err(HarnessError::ProbeItemMismatch),
    }
}
