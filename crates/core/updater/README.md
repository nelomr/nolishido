# nolishido-updater

[![crates.io](https://img.shields.io/crates/v/nolishido-updater?style=flat-square)](https://crates.io/crates/nolishido-updater)
[![docs.rs](https://img.shields.io/docsrs/nolishido-updater?style=flat-square)](https://docs.rs/nolishido-updater)
[![Licence](https://img.shields.io/crates/l/nolishido-updater?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)

A Rust library that gives a Tauri v2 app signed updates: it verifies the release manifest and its
timestamp against the app's trust root, follows the root rotations, and checks the downloaded artifact
before it is installed. Signatures are verified with
[`nolishido-trust`](https://crates.io/crates/nolishido-trust).

## Install

```toml
[dependencies]
nolishido-updater = "0.3"
tauri = "2.13"
```

## Overview

The full reference is on [docs.rs](https://docs.rs/nolishido-updater).

- **Release manifest and timestamp.** `verify_release` verifies both against the trusted primary root
  and matches them with the running platform and version.
- **Root chain.** `walk_root_chain` fetches and verifies each next root in turn; the accepted rotations
  are kept in a chain file on top of the embedded root, which `load_trust_roots` reads back at start.
- **Artifact check.** `check_artifact` checks the downloaded artifact's size, then its SHA-256, against
  the verified manifest.
- **Tauri glue.** `init(UpdaterConfig)` returns the plugin, registered after the updater and dialog
  plugins; it checks at start and then every 24 hours and exposes no command.
- **TLS provider.** Releases are fetched over rustls with the process default provider: the app
  installs the aws-lc-rs provider as the process default before the first check.

## Design

The release manifest and its timestamp are signed envelopes verified with `nolishido-trust`, under the
`release` and `timestamp` roles of the app's trust root. As in TUF, the timestamp binds the manifest by
the SHA-256 of its exact bytes and expires on its own, so an old manifest replayed with its old timestamp
is refused once that timestamp expires. Each signing key signs with Ed25519 and ML-DSA-65, both required.
Why these formats differ from TUF, and why the signatures are hybrid: [signatures.md](https://github.com/nelomr/nolishido/blob/main/docs/architecture/signatures.md).

## Stability

Versions are 0.x: the public API may break in a minor release. See the
[semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) and the
[changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Security notes

- An update is offered only when its manifest and timestamp verify against the trusted root, and
  installed only when the artifact matches the manifest.
- To report a vulnerability, follow
  [SECURITY.md](https://github.com/nelomr/nolishido/blob/main/SECURITY.md).

## Contributing

Pull requests are not accepted; see
[CONTRIBUTING.md](https://github.com/nelomr/nolishido/blob/main/CONTRIBUTING.md).

## Licence

[MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE); see also
[NOTICE](https://github.com/nelomr/nolishido/blob/main/NOTICE) and
[TRADEMARK.md](https://github.com/nelomr/nolishido/blob/main/TRADEMARK.md).
