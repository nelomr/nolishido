# Security

This page says what the core protects, what your app has to do, and what the core does not protect. Nobody independent has audited the code.

## What the core does

Each point holds for an app that uses that crate.

- `nolishido-shell` adds two commands of its own. In your app, a window can call one only if you grant it, as long as your `build.rs` lists your commands. Without that list, Tauri lets every window of your pages call both. The log plugin that it uses has one more, which no window can call unless you grant it. The log takes only the records of the core and of your app.
- `nolishido-vault`, with its feature `os-keychain`, keeps keys in the keychain of macOS or Windows. On Linux it has none, and your app has to provide one. `nolishido-store` keeps each database file encrypted.
- `nolishido-pack` refuses a pack that is not signed as it should be, and `nolishido-updater` checks an update before it is installed. The signed documents that they read carry two signatures for each key, Ed25519 and ML-DSA-65, and both have to be right.
- `nolishido-engine` refuses a text that holds a private key in the forms it knows. [What it does not see](https://github.com/nelomr/nolishido/blob/main/crates/core/engine/README.md#what-it-does-not-see) lists what gets through.
- `nolishido-https-client` asks over HTTPS and follows no redirect. When the host is read from data, such as a pack, it refuses one whose name leads to an address that is not public.

## What your app has to do

- Keep a strict content security policy in `tauri.conf.json`, such as the one in [Build an app](/app). The shell sets none.
- Treat your page as untrusted: check the input of each command you add, and grant it only to the windows that need it.
- Show the person the plan of a question, and send it only after they say yes.
- Show the texts of a pack and of an answer as plain text.
- If you use the updater, give no window a permission of the Tauri updater plugin (`updater:`).

The [duties](https://github.com/nelomr/nolishido/blob/main/docs/security/threat-model.md#duties) of an app that uses packs or updates are longer than this. Read them before you ship.

## What it does not protect

A signature says who signed. What they signed can still be false or harmful. The clock of the computer is trusted. A program that runs as the same user may be able to read the keys: Windows does not ask, and macOS asks before it lets one read them.

The [threat model](https://github.com/nelomr/nolishido/blob/main/docs/security/threat-model.md) covers the signed formats, the updater and the sending of a question, with what stops each attack and what [stays open](https://github.com/nelomr/nolishido/blob/main/docs/security/threat-model.md#limits-of-the-whole). The READMEs of the other crates have their own security notes.

## Report a vulnerability

Report it in private, through [GitHub](https://github.com/nelomr/nolishido/security/advisories/new). [SECURITY.md](https://github.com/nelomr/nolishido/blob/main/SECURITY.md) says which versions are supported.
