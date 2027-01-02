// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Scenarios "System with no random bytes" and "Short seed as it is kept" (vault), which need a system
//! whose random bytes are others.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use zeroize::Zeroizing;

use crate::adapters::Vault;
use crate::domain::{BundleId, KeychainError, SecretDocument, SigningKeyName, VaultError};
use crate::ports::{KeychainStore, RandomBytes};

/// The public key of the item of [`KEPT_ITEM`].
const PUBLIC: [u8; 32] = [
    0x01, 0xfa, 0x53, 0xfa, 0x5a, 0x7e, 0x77, 0x79, 0x8f, 0x88, 0x2e, 0xce, 0x20, 0xb1, 0xab, 0xc0,
    0x0b, 0xb3, 0x58, 0xa9, 0xe5, 0x5a, 0x20, 0x2d, 0x0d, 0x06, 0x76, 0xbd, 0x0c, 0xe3, 0x7a, 0x63,
];

/// The item of the signing key `first` whose short seed is the bytes 1 to 16. The 32 bytes of the key are
/// the first half of their SHA-512 (FIPS 180-4), calculated with another implementation.
const KEPT_ITEM: &str = concat!(
    r#"{"v":1,"algorithm":"ed25519-from-sha512-half","name":"first","seed":"AQIDBAUGBwgJCgsMDQ4PEA==","#,
    r#""public_key":"AfpT+lp+d3mPiC7OILGrwAuzWKnlWiAtDQZ2vQzjemM="}"#
);

/// A system whose random bytes fail.
struct NoRandomBytes;

impl RandomBytes for NoRandomBytes {
    fn fill(&self, _buffer: &mut [u8]) -> Result<(), VaultError> {
        Err(VaultError::RandomUnavailable)
    }
}

/// A system whose random bytes go up one by one from `next`.
struct CountedBytes {
    next: AtomicU8,
}

impl RandomBytes for CountedBytes {
    fn fill(&self, buffer: &mut [u8]) -> Result<(), VaultError> {
        for byte in buffer {
            *byte = self.next.fetch_add(1, Ordering::SeqCst);
        }
        Ok(())
    }
}

/// The service, the account and the text of an item.
type Item = (String, String, String);

/// A keychain in memory, empty at first, that keeps every write in order.
#[derive(Default)]
struct MemoryKeychain {
    writes: Mutex<Vec<Item>>,
}

impl MemoryKeychain {
    /// A copy of every write, the oldest first.
    fn writes(&self) -> Vec<Item> {
        self.writes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl KeychainStore for MemoryKeychain {
    fn read(&self, service: &str, account: &str) -> Result<Option<SecretDocument>, KeychainError> {
        let last = self
            .writes()
            .into_iter()
            .rfind(|(of, name, _)| of == service && name == account);
        Ok(last.map(|(_, _, text)| SecretDocument::new(Zeroizing::new(text.into_bytes()))))
    }

    fn write(
        &self,
        service: &str,
        account: &str,
        document: &SecretDocument,
    ) -> Result<(), KeychainError> {
        self.writes
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((
                service.to_owned(),
                account.to_owned(),
                String::from_utf8_lossy(document.bytes()).into_owned(),
            ));
        Ok(())
    }
}

/// A vault of `com.example.notes` over `keychain`, in a system whose random bytes are those of `random`.
fn notes_vault(
    keychain: Arc<dyn KeychainStore>,
    random: Arc<dyn RandomBytes>,
) -> Result<Vault, VaultError> {
    Ok(Vault {
        bundle_id: BundleId::new("com.example.notes".to_owned())?,
        keychain,
        random,
        item_lock: Mutex::new(()),
    })
}

/// Scenario "System with no random bytes": when the random bytes of the system fail, the vault refuses to
/// make the key `first`, and to make it with a short seed, with the error of the random bytes, and writes
/// nothing.
#[test]
fn system_with_no_random_bytes() {
    let keychain = Arc::new(MemoryKeychain::default());
    let vault =
        notes_vault(keychain.clone(), Arc::new(NoRandomBytes)).expect("the bundle id is valid");
    let first = SigningKeyName::new("first".to_owned()).expect("the name is valid");

    let requests = [
        ("making the key", vault.make_signing_key(&first)),
        (
            "making the key with a short seed",
            vault.make_signing_key_with_short_seed(&first),
        ),
    ];

    for (request, answer) in requests {
        assert!(
            matches!(answer, Err(VaultError::RandomUnavailable)),
            "{request} must be refused with the error of the random bytes, got {answer:?}"
        );
    }
    assert!(keychain.writes().is_empty(), "nothing must be written");
}

/// Scenario "Short seed as it is kept": with random bytes that are 1, 2, 3 and so on, the key `first` made
/// with a short seed has the public key of the bytes 1 to 16, and the only item is that of those bytes,
/// letter by letter.
#[test]
fn short_seed_as_it_is_kept() {
    let keychain = Arc::new(MemoryKeychain::default());
    let random = CountedBytes {
        next: AtomicU8::new(1),
    };
    let vault = notes_vault(keychain.clone(), Arc::new(random)).expect("the bundle id is valid");
    let first = SigningKeyName::new("first".to_owned()).expect("the name is valid");

    let made = vault.make_signing_key_with_short_seed(&first);

    assert!(
        matches!(made, Ok(public) if public == PUBLIC),
        "the vault must give the public key of the bytes 1 to 16, {PUBLIC:02x?}, got {made:02x?}"
    );
    assert_eq!(
        keychain.writes(),
        [(
            "com.example.notes".to_owned(),
            "signing-key.first".to_owned(),
            KEPT_ITEM.to_owned()
        )],
        "the only item must be that of the bytes 1 to 16, letter by letter"
    );
}
