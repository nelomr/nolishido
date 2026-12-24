# nolishido-store

[![crates.io](https://img.shields.io/crates/v/nolishido-store?style=flat-square)](https://crates.io/crates/nolishido-store)
[![docs.rs](https://img.shields.io/docsrs/nolishido-store?style=flat-square)](https://docs.rs/nolishido-store)
[![Licence](https://img.shields.io/crates/l/nolishido-store?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)

A Rust library that opens encrypted SQLite files: one for each module of a program, with a key of its own, and brings each
to the schema of its module with migrations. The encryption is that of
[SQLCipher](https://www.zetetic.net/sqlcipher/), and the keys come from
[`nolishido-vault`](https://crates.io/crates/nolishido-vault). It builds for native targets only.

## Install

```sh
cargo add nolishido-store
cargo add nolishido-vault --features os-keychain
```

Use both in the same version. See what the build needs, below.

## Overview

The full reference is on [docs.rs](https://docs.rs/nolishido-store).

- **One file for each module.** `Store::open` opens `<folder>/<trust domain>/<module>.db`, and creates it when it is
  absent. A trust domain is the scope of one master key: files that need a master key of their own go in another one.
- **Migrations.** A module gives an ordered list of SQL texts. Those that the file has not seen run in order, each in a
  transaction of its own. If one fails, the file stays at the one before it. A file of a newer schema is refused.
- **`rusqlite`.** `StoreConnection` gives the connection. Use the `rusqlite` that this crate exports,
  `nolishido_store::rusqlite`.

## Use

```rust
use std::error::Error;
use std::path::Path;

use nolishido_store::{Migration, ModuleName, Store};
use nolishido_vault::{KeyProvider, TrustDomainId};

const MIGRATIONS: &[Migration] = &[Migration {
    sql: "CREATE TABLE notes (id INTEGER PRIMARY KEY, text TEXT NOT NULL) STRICT",
}];

fn add_note(folder: &Path, vault: &dyn KeyProvider) -> Result<(), Box<dyn Error>> {
    let app = TrustDomainId::new("app".to_owned())?;
    let mut notes = Store::open(folder, ModuleName::new("notes")?, MIGRATIONS, vault, &app)?;
    let transaction = notes.connection_mut().transaction()?;
    transaction.execute("INSERT INTO notes (text) VALUES (?1)", ["Buy bread"])?;
    transaction.commit()?;
    Ok(())
}
```

`vault` is a `Vault` of `nolishido-vault`, whose README says how to make it. A program has one.

`Store::open` and every statement hold their thread. In async code, run them where blocking is allowed.

## Files

- **Durability.** Files are opened in WAL mode, with `synchronous = FULL` and `fullfsync = ON`: what is committed stays
  after a power cut, if the drive does what it is asked. On macOS a commit takes some 20 ms, so write many rows in one
  transaction.
- **Disk space.** What is deleted leaves free pages in the file. On the files that this version creates, the module
  gives them back to the disk with `PRAGMA incremental_vacuum`, read to its last row. The file shrinks at the next
  complete checkpoint, at the latest when the last connection closes.
- **Refused.** `ATTACH`, `VACUUM` and `VACUUM INTO` fail on the connection and in a migration. So do, when they are given
  a value, the pragmas that could write in clear or change the key: `temp_store`, those whose name begins with `cipher_`,
  and the others of SQLCipher for the key (`key`, `rekey`, `hexkey`, `hexrekey`, `textkey`, `textrekey`, `cipher`,
  `rekey_cipher`, `kdf_iter`, `fast_kdf_iter` and `rekey_kdf_iter`). With no value they are allowed. Whoever has the
  connection as `&mut` can take that guard away, by setting another authorizer.
- **Temporary tables** stay in memory.
- **Not for the caller.** `PRAGMA user_version` counts the migrations.
- **Of the whole process.** On another SQLCipher connection of the same program, which this crate does not guard, a pragma
  `cipher_default_...` also changes the files that this crate opens after it: the ones that exist may not open, and new
  ones may have another format.
- **Foreign keys** are checked.

## Migrations

- Add new ones at the end. Never change, move or take away one that was released: a file remembers only how many have run.
- Write no `BEGIN` and no `COMMIT`: the store opens and ends the transaction.
- `PRAGMA foreign_keys` does nothing in a migration, since it runs in a transaction.

## What the build needs

- A C compiler. SQLCipher is built from source, and so are the libraries of `nolishido-vault`.
- On macOS, the cryptography of SQLCipher is that of the system.
- On any other system, OpenSSL is built from source too, which needs Perl and make (nmake with MSVC).
- `rusqlite` is asked for in one exact version, 0.44.0. A program that needs another one, or another
  `libsqlite3-sys`, does not resolve. A new version of it here is a new minor version.
- Leave `LIBSQLITE3_SYS_USE_PKG_CONFIG`, `LIBSQLITE3_FLAGS` and, on macOS, the `OPENSSL_` variables unset: they change
  which SQLCipher or which cryptography is used.

A program that ships this crate ships SQLCipher too, and OpenSSL where it is built. Their licences ask for a notice.

## Stability

Versions are 0.x: the public API may break in a minor release. The file format and the keychain item carry a version: one
that this crate does not know is refused, and nothing is changed. See the
[semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) and the
[changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Security notes

- **Protected**: the content of the file and of its WAL, against whoever has the files and not the keychain.
- **Not protected**: the names of the trust domains and of the modules, and the size and the dates of the files.
- **Not noticed**: a file that is replaced by an older copy of itself.
- **Not protected** either: from a program that runs as the same user and can read the keychain, or the memory of the
  process. Rows, pages and keys are in memory while a file is open, and are not all wiped after it.
- **A lost master key** means that the files are lost, with no way to recover them. `Store::open` answers
  `StoreError::Vault(VaultError::MissingMasterKey)` and changes nothing. To begin again, delete the folder of the trust
  domain.
- Files are created with the default permissions of the system.
- No error of this crate holds a key, a path or the text of a statement, and it logs none of them. An error of `rusqlite`,
  from a statement of the caller, can hold that text.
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
