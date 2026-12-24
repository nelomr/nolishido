---
default: minor
---

# Publish nolishido-vault and nolishido-store

Both are on crates.io for the first time. `nolishido-vault` keeps master keys in the OS keychain and derives the key of
each file. `nolishido-store` opens one encrypted SQLite file per module and runs its migrations.
