---
default: minor
---

# Refuse `ATTACH` in a migration, and make a vault with two arguments

`nolishido-store`:

- A migration that runs `ATTACH` fails, as a statement of the connection does. Before, it could write a file that was not
  encrypted.
- The connection and the migrations refuse, when they are given a value, `PRAGMA temp_store`, every pragma of SQLCipher
  whose name begins with `cipher_`, and its other pragmas for the key, such as `key`, `rekey` and `kdf_iter`. Some of them
  could write in clear, and others left files that did not open again.
- Two opens of the same file at once run each pending migration once. Before, the second could run it again.
- `StoreConnection` no longer prints the path of its file with `Debug`.
- The feature `backup` of `rusqlite` is no longer on.

`nolishido-vault`:

- `Vault::new` takes the bundle id and the keychain. `RandomBytes`, `AwsLcRandomBytes` and `FileKey::new` are not public
  any more.

`OsKeychain`, `Store` and `StoreError::Migration` are `#[non_exhaustive]`. Each crate has a README.
