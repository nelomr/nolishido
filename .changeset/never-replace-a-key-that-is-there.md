---
default: patch
---

# Never replace a key that macOS did not show

This is about `nolishido-vault` with the feature `os-keychain` on macOS, until 0.5.0. When macOS cannot open the file of
the keychain at that moment, for example because the process has no file descriptors left, it can answer that there is
no item. If the caller also said that there were no files (`FilesExist::No`) and the file opened again right after, the
vault replaced the master key, and the files made with the old one do not open. `nolishido-store` looks for the files
and says when there are some, and then nothing was replaced. We know of no lost key: we saw it by causing it.

Now the keychain is opened first, and one that does not open is `VaultError::KeychainUnavailable`. macOS holds a
keychain open for some seconds after each use. Then, in a rare case that nobody has seen, it can still answer that there
is no item. The same can happen for an instant while another process writes over that item. A new key is added, and on
macOS it never replaces an item, so nothing is replaced then. The items that exist are read as before, and there is
nothing to do.

- `KeychainStore` has one more function, `add`, with a default. Who implements the trait changes nothing.
- `KeychainError` has `ItemExists`.
- On macOS, `security-framework` takes the place of `apple-native-keyring-store`. When the keychain is locked, macOS
  asks for its password also when there is no item yet.
- On Windows, two processes that make the same key at once can still lose one.
