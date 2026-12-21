# Changelog

## 0.3.1 (2026-12-21)

### Features

- check and install signed updates
- release guard check for test build markers, the root key id and workflow secrets
- publish nolishido-trust and nolishido-updater

#### Check and install signed updates

Add the nolishido-updater crate: it verifies a release manifest and its timestamp against the primary
root, keeps the rotated root chain on top of the embedded root, and checks a downloaded artifact against
the manifest before it installs. The trust crate exposes `Version::get`, `lowercase_hex` and
`sha256_from_lowercase_hex` publicly.

#### Publish nolishido-trust and nolishido-updater

The trust and updater crates are published on crates.io next to the shell. The public enums of
nolishido-trust that may grow, all but `HostAnswer`, are `#[non_exhaustive]`.

### Fixes

- give the end-to-end updater build serde_json for the generated context

## 0.3.0 (2026-12-20)

### Breaking Changes

- add the timestamp role as a sixth primary role never delegable by third-party roots

### Features

- add signEnvelope and the host-agnostic envelope subpath

## 0.2.0 (2026-12-20)

### Breaking Changes

- remove the deprecated PACKAGE_NAME export

## 0.1.11 (2026-12-20)

### Features

- read and write keychain items through the OS keychain with local persistence on Windows
- master keys in the OS keychain and HKDF file key derivation (#23)
- record the cipher format version per file in the keychain item (#26)
- open one encrypted SQLCipher file per module through the vault (#27)
- run each module's migrations in order, one transaction per step (#28)
- log through the log facade without key material (#30)

## 0.1.10 (2026-12-19)

### Features

- redact file keys and keychain secrets in Debug and Display (#20)

## 0.1.9 (2026-12-19)

### Features

- scaffold the vault and store crates with the vault ports and types (#18)

### Fixes

- list the vault and store crates in the release-file table

## 0.1.8 (2026-12-19)

### Features

- validate signed packs with the wasm verifier (#16)

## 0.1.7 (2026-12-19)

### Features

- sign packs in the DSSE envelope with Ed25519 and ML-DSA-65 (#14)

## 0.1.6 (2026-12-19)

### Features

- verify and install signed packs against the trust chain (#12)

## 0.1.5 (2026-12-18)

### Features

- add trust roots with scoped third-party import and list rotation
- trust roots with scoped third-party import and list rotation (#10)

## 0.1.4 (2026-12-18)

### Features

- verify the publishers list and the registry index
- refuse expired metadata at the acquisition gate
- refuse metadata rollback and enforce embedded minimum versions
- bind the registry index to the acquired publishers list
- verify and acquire the publishers list and the registry index (#8)

### Fixes

- keep the highest seen version when records arrive out of order

## 0.1.3 (2026-12-18)

### Features

- verify self-signed root metadata
- rotate root metadata from version N to N+1
- verify and rotate root metadata (#6)

### Fixes

- accept the envelope and root metadata only as JSON objects

## 0.1.2 (2026-12-18)

### Features

- scaffold the nolishido-trust crate
- declare the trust ports and domain types
- scaffold nolishido-trust with its ports (#2)
- verify the signed envelope shape and signatures
- require both hybrid signatures per key
- refuse small-order Ed25519 public keys
- count distinct role keys toward the threshold
- verify the signed envelope (#5)

### Fixes

- validate knope on the pull request branch tip
- validate knope on an ephemeral local branch

## 0.1.1 (2026-12-18)

### Fixes

#### Expand the package READMEs

Rewrite the READMEs of nolishido-shell, @nolishido/ui and @nolishido/pack-sdk and add package metadata.

## 0.1.0 (2026-12-17)

Initial public release of the core zone under MPL-2.0.
