# nolishido-trust

[![crates.io](https://img.shields.io/crates/v/nolishido-trust?style=flat-square)](https://crates.io/crates/nolishido-trust)
[![docs.rs](https://img.shields.io/docsrs/nolishido-trust?style=flat-square)](https://docs.rs/nolishido-trust)
[![Licence](https://img.shields.io/crates/l/nolishido-trust?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)

A Rust library that verifies a chain of signed metadata: a trust root, the envelopes signed by its
roles, the publishers list and the registry index, with anti-rollback on every version it accepts. The
domain is pure; the clock, the record of seen versions, the digests and the signature algorithms reach
it through ports.

## Install

```sh
cargo add nolishido-trust
```

## Overview

The full reference is on [docs.rs](https://docs.rs/nolishido-trust).

- **Root metadata and its rotation.** `verify_root` checks initial root metadata against a threshold
  of its own `root` keys; `VerifiedRoot::rotate` accepts root N+1 only when the `root` keys of both
  root N and root N+1 reach their thresholds.
- **Signed envelopes.** `verify_envelope` accepts an envelope when the threshold of distinct keys of a
  role each carry a valid Ed25519 and a valid ML-DSA-65 signature; both are required.
- **Publishers list and registry index.** `verify_publishers_list` and `verify_registry_index` verify
  the signed list of publishers and the signed index of packs against the roles of a trusted root. Each
  has up to 8 MiB (`MetadataKind::byte_limit`), and its signatures are checked before its content.
- **Anti-rollback.** The version of an accepted document is recorded through `SeenVersions` for each key
  that signed it. One below the highest that a threshold of the current keys has reached is refused.
- **Ports.** `Clock`, `Digest`, `SeenVersions` and `SignatureAlgorithm`. Native builds ship the
  aws-lc-rs adapters (`AwsLcEd25519`, `AwsLcMlDsa65`, `AwsLcSha256`); `InMemorySeenVersions` is an
  in-memory record.

## Design

The model is TUF's: roles with thresholds, root rotation signed by the old and the new root, expiry and
anti-rollback. The formats are not TUF metadata. Envelopes sign exact payload bytes with the DSSE v1
pre-authentication encoding, not canonical JSON; a key id hashes the raw Ed25519 and ML-DSA-65 public
keys, so it names the hybrid pair as one key; unknown members are refused. A key counts only with both
signatures valid, which a TUF threshold cannot express. The reasons, the costs and the conditions for
TUF compatibility are in [signatures.md](https://github.com/nelomr/nolishido/blob/main/docs/architecture/signatures.md).

## Stability

Versions are 0.x: the public API may break in a minor release. See the
[semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) and the
[changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Security notes

- Every signed format carries a list of signatures with an algorithm id per entry; a key counts only
  when its Ed25519 and ML-DSA-65 signatures are both valid.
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
