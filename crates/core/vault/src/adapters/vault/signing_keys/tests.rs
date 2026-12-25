// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "System with no random bytes" (vault): when the random bytes of the system fail, the vault
//! refuses to make the key `first` with the error of the random bytes, and writes nothing.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use crate::adapters::Vault;
use crate::domain::{BundleId, KeychainError, SecretDocument, SigningKeyName, VaultError};
use crate::ports::{KeychainStore, RandomBytes};

/// A system whose random bytes fail.
struct NoRandomBytes;

impl RandomBytes for NoRandomBytes {
    fn fill(&self, _buffer: &mut [u8; 32]) -> Result<(), VaultError> {
        Err(VaultError::RandomUnavailable)
    }
}

/// An empty keychain in memory that counts its writes.
#[derive(Default)]
struct EmptyKeychain {
    writes: AtomicUsize,
}

impl KeychainStore for EmptyKeychain {
    fn read(
        &self,
        _service: &str,
        _account: &str,
    ) -> Result<Option<SecretDocument>, KeychainError> {
        Ok(None)
    }

    fn write(
        &self,
        _service: &str,
        _account: &str,
        _document: &SecretDocument,
    ) -> Result<(), KeychainError> {
        self.writes.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

#[test]
fn system_with_no_random_bytes() {
    let keychain = Arc::new(EmptyKeychain::default());
    let vault = Vault {
        bundle_id: BundleId::new("com.example.notes".to_owned()).expect("the bundle id is valid"),
        keychain: keychain.clone(),
        random: Arc::new(NoRandomBytes),
        item_lock: Mutex::new(()),
    };
    let first = SigningKeyName::new("first".to_owned()).expect("the name is valid");

    let made = vault.make_signing_key(&first);

    assert!(
        matches!(made, Err(VaultError::RandomUnavailable)),
        "the vault must refuse with the error of the random bytes, got {made:?}"
    );
    assert_eq!(
        keychain.writes.load(Ordering::SeqCst),
        0,
        "nothing must be written"
    );
}
