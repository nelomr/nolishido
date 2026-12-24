# nolishido-vault

[![crates.io](https://img.shields.io/crates/v/nolishido-vault?style=flat-square)](https://crates.io/crates/nolishido-vault)
[![docs.rs](https://img.shields.io/docsrs/nolishido-vault?style=flat-square)](https://docs.rs/nolishido-vault)
[![Licence](https://img.shields.io/crates/l/nolishido-vault?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)

A Rust library that keeps random master keys in the keychain of the operating system, and gives the keys of encrypted
files, which it derives from them. [`nolishido-store`](https://crates.io/crates/nolishido-store) opens encrypted SQLite
files with it. It builds for native targets only.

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
- **Ports.** `KeychainStore` is the keychain, and a caller may implement it. `KeyProvider` is what the store asks for, and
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

## The feature `os-keychain`

It adds `OsKeychain`, on macOS (the login keychain) and on Windows (the Credential Manager). docs.rs builds the
documentation for Linux, so it does not show this type.

On any other system the feature adds nothing. There, implement `KeychainStore`, and add
[`zeroize`](https://crates.io/crates/zeroize) 1 for the bytes of `SecretDocument`.

Building needs a C compiler, for [`aws-lc-rs`](https://crates.io/crates/aws-lc-rs), which says what else it asks for on
each system.

## What the caller has to know

- **One `Vault` for each process, and one process for each bundle id.** Two that start at the same time can each make a
  master key. The last one written stays, and the files made with the other never open again.
- **Never change the bundle id, a trust domain or a file id after a release.** Each leads to another key.
- **A lost master key is lost.** There is no backup and no way to recover it. It is lost with its keychain item, for
  example when the system is installed again, or when the files are moved to another machine without it. The files of its
  trust domain never open again.
- **A lost master key is not replaced while files exist.** The answer is `VaultError::MissingMasterKey`. The caller says
  whether files exist, with `FilesExist`: `No` when there are some and the master key is missing makes a new key, and they
  never open again. `nolishido-store` looks at the folder and says it.
- **Windows** limits an item to 2,560 bytes. It has room for at least 60 files in each trust domain. With one more than
  fit, the answer is `VaultError::KeychainUnavailable`. The items stay on the machine and do not roam.

## Stability

Versions are 0.x: the public API may break in a minor release. The keychain item carries a version: one that this crate
does not know is refused, and nothing is changed. The format of each file is only recorded here; `nolishido-store`
refuses one that it does not know. See the [semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md)
and the [changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Security notes

- A file key can be read by whoever holds the `Vault`, with `file_key` and `expose_hex`: a store needs it. No function
  gives a master key, but a `KeychainStore` sees it, since it is in the document that it reads and writes.
- No error, `Debug` or `Display` of this crate holds a key, and it writes none to the log. At `debug`, `keyring-core` logs
  the bundle id and the name of the item, not its secret.
- Not protected: a program that runs as the same user and that the system lets read the keychain, or that can read the
  memory of the process.
- Keys are zeroized when they are dropped. Copies can stay in memory that this crate does not hold: those of the system
  and of the keychain libraries, those left on the stack when a value moves, and those of the reader of an item that is
  damaged.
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
