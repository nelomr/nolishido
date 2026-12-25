---
default: minor
---

# Keep a signing key in the vault

`nolishido-vault` can make an Ed25519 key, keep it in the keychain of the system and sign with it. Nothing gives its
secret, and there is no backup of it.

- `Vault::make_signing_key` makes the key of a `SigningKeyName` and gives its public key. It never replaces one, but on
  Windows when two processes make the same key at once.
- `Vault::signing_public_key` gives the public key, or says that there is none.
- `Vault::sign` signs the bytes that it is given.
- `VaultError` has `SigningKeyExists`, `MissingSigningKey` and `SigningFailed`.

The README now says that macOS asks for the keychain again after each update of an app that is not signed with Developer
ID.
