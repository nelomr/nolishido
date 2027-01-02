---
default: minor
---

# Make a signing key with a short seed

`nolishido-vault` can make a signing key from 16 random bytes and export them, for a program that opens a key only from
such a seed. The private key is the first half of their SHA-512.

- `Vault::make_signing_key_with_short_seed` makes the key, and `Vault::export_short_seed` gives the 16 bytes in a
  `ShortSigningKeySeed`, which is wiped when it is dropped and whose debug text is `[REDACTED]`.
- `VaultError::NoShortSeed` is the answer for a key that was made from 32 bytes.
- The keys that are there do not change. An earlier version refuses a key with a short seed as a corrupt item, and
  leaves it as it is.
