# nolishido-vault

[![crates.io](https://img.shields.io/crates/v/nolishido-vault?style=flat-square)](https://crates.io/crates/nolishido-vault)
[![docs.rs](https://img.shields.io/docsrs/nolishido-vault?style=flat-square)](https://docs.rs/nolishido-vault)
[![Licence](https://img.shields.io/crates/l/nolishido-vault?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)

A Rust library that keeps random master keys in the keychain of the operating system, and gives the keys of encrypted
files, which it derives from them. It also keeps signing keys, and gives their public keys and signatures, and the
secret of one only when it is exported. [`nolishido-store`](https://crates.io/crates/nolishido-store) opens encrypted
SQLite files with it. It builds for native targets only.

## Install

```sh
cargo add nolishido-vault --features os-keychain
```

The feature is off by default. Without it, the crate has no access to the keychain of the system.

## Overview

The full reference is on [docs.rs](https://docs.rs/nolishido-vault).

- **Master keys.** `Vault` keeps one random 256-bit key for each trust domain, which is the scope of one master key. Each
  is one keychain item, whose service is the bundle id of the app.
- **File keys.** Each file has a key of its own, derived with HKDF-SHA256 from the master key, the trust domain and the
  id of the file. File keys are never stored.
- **Cipher format.** The item also keeps, for each file, the version of the format that it is encrypted with.
- **Signing keys.** `Vault` makes an Ed25519 key with the name that the caller gives, keeps it in a keychain item of its
  own, gives its public key and signs with it. It can make the key with a short seed, of 16 bytes, for a program that
  takes only those. It gives the secret only with `export_signing_key` and `export_short_seed`, and no function brings
  one in.
- **Ports.** `KeychainStore` is the keychain, and a caller may implement it. Write its `add` too
  when the storage can add without replacing: the one that comes with it looks first and then writes. `KeyProvider` is what the store asks for, and
  only `Vault` implements it.

## Use

```rust
use std::error::Error;
use std::sync::Arc;

use nolishido_vault::{BundleId, KeychainStore, Vault};

fn vault(keychain: Arc<dyn KeychainStore>) -> Result<Vault, Box<dyn Error>> {
    let bundle_id = BundleId::new("com.example.notes".to_owned())?;
    Ok(Vault::new(bundle_id, keychain))
}
```

On macOS and Windows, give it `Arc::new(OsKeychain::new())`. A bundle id is in lower case and has at least one dot.

## Sign

```rust
use nolishido_vault::{SigningKeyName, Vault, VaultError};

fn signed(vault: &Vault, bytes: &[u8]) -> Result<([u8; 32], [u8; 64]), VaultError> {
    let name = SigningKeyName::new("release-notes".to_owned())?;
    let public_key = match vault.signing_public_key(&name)? {
        Some(public_key) => public_key,
        None => vault.make_signing_key(&name)?,
    };
    Ok((public_key, vault.sign(&name, bytes)?))
}
```

Do as here only when a lost key can be replaced with no harm. Else note the public key, and check each signature with
it. When the vault says that there is none, or gives another, ask again before you say that the key is lost: one answer
of "there is none" is not proof.

## Export a signing key

```rust
use nolishido_vault::{SigningKeyName, SigningKeySeed, Vault, VaultError};

fn exported(vault: &Vault) -> Result<SigningKeySeed, VaultError> {
    let name = SigningKeyName::new("release-notes".to_owned())?;
    vault.export_signing_key(&name)
}
```

`expose_bytes` gives the 32 bytes of the private key of RFC 8032. Whoever has them signs as you, for ever, and there is
no way to call them back. Let only a person ask for them. Make the public key from them again and compare it with the
one that you noted before anybody relies on the copy. Never give them to a page or a log.

To move a `SigningKeySeed` copies no secret, and it is wiped when it is dropped. The library does not wipe the copies
that you make of the bytes, what is left in the registers of the processor, nor what the system writes to disk from
memory.

## Make a key with a short seed

```rust
use nolishido_vault::{ShortSigningKeySeed, SigningKeyName, Vault, VaultError};

fn made_and_exported(vault: &Vault) -> Result<ShortSigningKeySeed, VaultError> {
    let name = SigningKeyName::new("release-notes".to_owned())?;
    vault.make_signing_key_with_short_seed(&name)?;
    vault.export_short_seed(&name)
}
```

Use it only when another program has to open the key from 16 bytes. The private key is the first half of their SHA-512,
so there is no way back from it: `export_signing_key` gives the 32 bytes, and only `export_short_seed` the 16. For a key
that `make_signing_key` made, the answer is `VaultError::NoShortSeed`. All that is said above of an export holds.

## The feature `os-keychain`

It adds `OsKeychain`, on macOS (the login keychain) and on Windows (the Credential Manager). docs.rs builds the
documentation for Linux, so it does not show this type.

On any other system the feature adds nothing. There, implement `KeychainStore`, and add
[`zeroize`](https://crates.io/crates/zeroize) 1 for the bytes of `SecretDocument`.

Building needs a C compiler, for [`aws-lc-rs`](https://crates.io/crates/aws-lc-rs), which says what else it asks for on
each system.

## What the caller has to know

- **One `Vault` for each process, and one process for each bundle id.** On Windows, two that start at the same time can
  each make the same key. The last one written stays: the files made with the other never open again, or its public key
  has no key. macOS refuses the second one, and the vault uses the first master key. On both, one can lose the cipher
  format that the other recorded for a file.
- **Never change the bundle id, a trust domain, a file id or the name of a signing key after a release.** Each leads to
  another key.
- **A lost master key is lost.** There is no backup and no way to recover it. It is lost with its keychain item, for
  example when the system is installed again, or when the files are moved to another machine without it. The files of
  its trust domain never open again.
- **A lost master key is not replaced while files exist.** The answer is `VaultError::MissingMasterKey`. The caller says
  whether files exist, with `FilesExist`: `No` when there are some and the master key is missing makes a new key, and
  they never open again. `nolishido-store` looks at the folder and says it.
- **A lost signing key is lost**, with all that only its signature opens. An export made before is the only backup, and
  no function brings a key in again. Do not count on the copies of the system: iCloud does not take the login keychain of
  macOS, and a copy of its file
  [may not open on another Mac](https://developer.apple.com/documentation/technotes/tn3137-on-mac-keychains).
- **After an error of `make_signing_key` or `make_signing_key_with_short_seed`, ask for the public key before trying
  again.** The key may be there. `VaultError::SigningKeyExists` means that there is a signing key with this name, of
  either kind, and that this call gave none.
- **macOS may ask the person, and the call waits.** It asks when the keychain is locked, also for an item that is not
  there, and when the app is not the one that made the item. For macOS an app signed with a certificate that is not of
  Apple, or with none, is another one **after each update**: it asks for each item. An app signed with Developer ID is
  the same while its team is the same. A refusal is `VaultError::KeychainUnavailable`, and nothing is lost. While
  `make_signing_key` or `make_signing_key_with_short_seed` waits, a request for a file key of that `Vault` waits too.
- **Windows** limits an item to 2,560 bytes. It has room for at least 60 files in each trust domain. With one more than
  fit, the answer is `VaultError::KeychainUnavailable`. The items stay on the machine and do not roam.

## Stability

Versions are 0.x: the public API may break in a minor release. The keychain item carries a version, and that of a signing
key an algorithm: one that this crate does not know is refused, and nothing is changed. So an earlier version of this
crate refuses a key with a short seed as a corrupt item. The format of each file is only recorded here;
`nolishido-store` refuses one that it does not know. See the [semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md)
and the [changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Security notes

- A file key can be read by whoever holds the `Vault`, with `file_key` and `expose_hex`: a store needs it. No function
  gives a master key, but a `KeychainStore` sees it, since it is in the document that it reads and writes. It sees the
  secret of the signing keys too.
- `sign` signs any bytes. Whoever holds the `Vault` decides which, so never let a page or a file choose them.
- `export_signing_key` and `export_short_seed` give the secret to whoever holds the `Vault`. Give the other parts of a program the port
  `KeyProvider`, which can neither sign nor export. The value is wiped when it is dropped; the copies that you make of it
  are yours to wipe.
- No error, `Debug` or `Display` of this crate holds a key, and it writes none to the log. On Windows, at
  `debug`, `keyring-core` logs the bundle id and the name of the item, not its secret.
- Not protected: a program that runs as the same user and that the system lets read the keychain, or that can read the
  memory of the process. Windows lets every program of the same user, with no question. macOS asks before
  one reads an item, but not before it deletes it, or writes over it without reading it.
- Keys are zeroized when they are dropped. Copies can stay in memory that this crate does not hold: those of the system
  and of the keychain libraries, those left on the stack when a value moves, and those of the reader of an item that is
  damaged. The stack that the hash of a short seed used is overwritten, as far as the compiler lets it.
- This crate has had no independent security audit.
- How this crate is checked is in
  [testing.md](https://github.com/nelomr/nolishido/blob/main/docs/testing.md).
- To report a vulnerability, follow
  [SECURITY.md](https://github.com/nelomr/nolishido/blob/main/SECURITY.md).

## Contributing

Pull requests are not accepted; see
[CONTRIBUTING.md](https://github.com/nelomr/nolishido/blob/main/CONTRIBUTING.md).

## Licence

[MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE); see also
[NOTICE](https://github.com/nelomr/nolishido/blob/main/NOTICE) and
[TRADEMARK.md](https://github.com/nelomr/nolishido/blob/main/TRADEMARK.md).
