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

```sh
cargo add nolishido-updater
```

It needs Tauri 2.13 or later. The app also registers `tauri-plugin-updater` and `tauri-plugin-dialog`, and installs
a rustls provider. Give the app a version of three numbers, such as 1.4.0: with any other no update is offered, and only
the log says so.

## Overview

The full reference is on [docs.rs](https://docs.rs/nolishido-updater).

- **Release manifest and timestamp.** `verify_release` verifies the current release and gives the update
  when it is newer and has a target for the platform.
- **Root chain.** `walk_root_chain` fetches and verifies each next root in turn; the accepted rotations
  are kept in a chain file on top of the embedded root, which `load_trust_roots` reads back at start.
- **Roots for the rest of the app.** The setup of the plugin loads the trust roots and manages `RootChain`
  (`app.try_state::<RootChain>()`), so register the plugins that need it after this one. `in_force` gives the roots
  that judge now, and the earlier versions of the primary root, at once and with no network. `newest` asks the release
  location and gives roots only when it says that there is no later version; otherwise it fails, and what was verified
  before the failure stays in force. It blocks, waiting for a check that runs and then for each document, so call it
  from a blocking task: called from an async task it panics, and the checks for updates and later calls of `newest`
  fail until the app starts again. The roots of both may have expired: whoever takes metadata with them judges that.
  When the embedded root does not verify or the app has no data directory, there is no `RootChain`; the log says why
  and the app starts.
- **Artifact check.** `check_artifact` checks the downloaded artifact's size, then its SHA-256, against
  the verified manifest.
- **Tauri glue.** `init(UpdaterConfig)` returns the plugin, registered after the updater and dialog
  plugins; it checks at start, 24 hours after a confirmed check and one hour after a failed one, and
  tells the user when none is confirmed for 14 days and two in a row have failed, and when an accepted
  update is not installed. A random part is added to each wait. An invisible character of the release
  notes is shown as its code. It exposes no command. It logs each failure in its own words, by kind: the
  log holds no text of the release host, no path and no text of the system.
- **Limits.** Each release document has up to 1 MiB and 30 seconds; an artifact up to its signed size,
  one hour, and 30 seconds without a byte. No redirect is followed. The headers and client options set
  on the updater plugin do not apply to these requests.
- **Update record.** `update-record.json` in the app data directory keeps the time of the last confirmed
  check, or of the start of the count before the first one, and the newest release manifest verified. A
  release older than that one, while the current `release` keys verify it, or than the running version,
  is refused.
- **TLS provider.** Releases are fetched over rustls with the process default provider: the app
  installs the aws-lc-rs provider as the process default before the first check or call of `newest`.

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
- A newer release whose offered url or version differs from its manifest is not offered, and the check
  counts as failed.
- Give no window a permission of `tauri-plugin-updater` (`updater:`): its commands check and install by the
  configuration of that plugin, without the checks of this crate.
- What this crate protects against, what stays open, and the
  [duties](https://github.com/nelomr/nolishido/blob/main/docs/security/threat-model.md#duties) of the app that uses it:
  [threat model](https://github.com/nelomr/nolishido/blob/main/docs/security/threat-model.md).
- To report a vulnerability, follow
  [SECURITY.md](https://github.com/nelomr/nolishido/blob/main/SECURITY.md).

## Contributing

Pull requests are not accepted; see
[CONTRIBUTING.md](https://github.com/nelomr/nolishido/blob/main/CONTRIBUTING.md).

## Licence

[MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE); see also
[NOTICE](https://github.com/nelomr/nolishido/blob/main/NOTICE) and
[TRADEMARK.md](https://github.com/nelomr/nolishido/blob/main/TRADEMARK.md).
