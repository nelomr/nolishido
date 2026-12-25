---
default: minor
---

# Export a signing key from the vault

`nolishido-vault` can give the secret of a signing key that it keeps, so that its owner has a copy outside the computer.
Whoever has it signs as the owner, for ever.

- `Vault::export_signing_key` gives the 32 bytes of the private key of RFC 8032, after the checks that `sign` makes.
- They come in a `SigningKeySeed`, which is wiped when it is dropped, and whose debug text is `[REDACTED]`.
- No function brings a key in.
