// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenario "Keychain that cannot be read" (vault): when the reads of the keychain fail, asking for the
//! public key of `first`, signing with it and making it all end with the error of the keychain, and
//! nothing is written, though the keychain would take it.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use nolishido_vault::{KeychainError, KeychainStore, SecretDocument, VaultError};

use crate::notes_vault::{key_name, notes_vault};

/// A keychain whose reads fail and whose writes are taken and counted.
#[derive(Default)]
struct UnreadableKeychain {
    writes: AtomicUsize,
}

impl KeychainStore for UnreadableKeychain {
    fn read(
        &self,
        _service: &str,
        _account: &str,
    ) -> Result<Option<SecretDocument>, KeychainError> {
        Err(KeychainError::Unavailable)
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
fn keychain_that_cannot_be_read() {
    let keychain = Arc::new(UnreadableKeychain::default());
    let vault = notes_vault(keychain.clone()).expect("the bundle id is valid");
    let first = key_name("first").expect("the name is valid");

    let requests = [
        (
            "asking for the public key",
            vault.signing_public_key(&first).map(drop),
        ),
        ("signing", vault.sign(&first, b"bytes").map(drop)),
        ("making the key", vault.make_signing_key(&first).map(drop)),
    ];

    for (request, answer) in requests {
        assert!(
            matches!(
                answer,
                Err(VaultError::KeychainUnavailable(KeychainError::Unavailable))
            ),
            "{request} must end with the error of the keychain, got {answer:?}"
        );
    }
    assert_eq!(
        keychain.writes.load(Ordering::SeqCst),
        0,
        "nothing must be written"
    );
}
