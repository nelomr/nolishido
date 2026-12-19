# @nolishido/pack-sdk

[![npm](https://img.shields.io/npm/v/@nolishido/pack-sdk?style=flat-square)](https://www.npmjs.com/package/@nolishido/pack-sdk)
[![Licence](https://img.shields.io/npm/l/@nolishido/pack-sdk?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)
[![Types included](https://img.shields.io/badge/types-included-blue?style=flat-square)](https://github.com/nelomr/nolishido/tree/main/packages/core/pack-sdk)

## What it is

The publisher's authoring tool for packs. It signs a pack into the signed envelope the Nolishido
verifier reads, with one Ed25519 and one ML-DSA-65 signature per key, and computes the key id each
signature is listed under. The runtime verifier is the Rust one; see the pack architecture notes
linked below.

## Status

Versions are 0.x: the public API may break in a minor release. Today the package signs packs and
computes key ids; it does not validate the pack manifest (the payload bytes are signed as given).

## Install

```sh
pnpm add @nolishido/pack-sdk@^0.1.0
```

## Requirements

- Node.js 26 or later: signing and hashing use the native `node:crypto` (Ed25519, ML-DSA-65,
  SHA-256).
- ESM only.
- TypeScript types are included (`dist/index.d.mts`). They import `KeyObject` from `node:crypto`, so
  TypeScript consumers need `@types/node`.
- No runtime dependencies.

## Usage

```ts
import { readFileSync } from "node:fs";

import { signPack, type SigningKey } from "@nolishido/pack-sdk";

// Your publisher key: node:crypto private keys, loaded from wherever you keep them.
const key: SigningKey = { ed25519: ed25519PrivateKey, mlDsa65: mlDsa65PrivateKey };

const envelope = signPack(readFileSync("pack.json"), [key]); // Uint8Array, compact UTF-8 JSON
```

Keys are passed on each call and never stored by the SDK.

`computeKeyId` takes the raw public keys (32-byte Ed25519, 1952-byte ML-DSA-65), not SPKI DER, and
does not check their lengths.

## API

| Export         | Type                                                                                | Description                                                                                                                                                                                                                                  |
| -------------- | ----------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `signPack`     | `(payload: Uint8Array, keys: readonly [SigningKey, ...SigningKey[]]) => Uint8Array` | The signed envelope of `payload` as compact UTF-8 JSON: `payloadType` (`application/vnd.nolishido.pack+json`), `payload` and `signatures[{alg, keyid, sig}]` (standard padded base64). Per key, one `ed25519` and one `ml-dsa-65` signature. |
| `computeKeyId` | `(ed25519PublicKey: Uint8Array, mlDsa65PublicKey: Uint8Array) => string`            | The key id of a key from its raw public keys (Ed25519 32 bytes, ML-DSA-65 1952 bytes): 64 lowercase hex characters.                                                                                                                          |
| `SigningKey`   | `{ ed25519: KeyObject; mlDsa65: KeyObject }`                                        | One publisher key: its `node:crypto` Ed25519 and ML-DSA-65 private keys.                                                                                                                                                                     |

`PACKAGE_NAME` is still exported but deprecated; it is not part of the authoring API and stays until
0.2.

## Stability

See the [semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) and the
[changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Links

- [Repository](https://github.com/nelomr/nolishido)
- [Pack architecture](https://github.com/nelomr/nolishido/blob/main/docs/architecture/pack.md)
- [Contributing](https://github.com/nelomr/nolishido/blob/main/CONTRIBUTING.md): pull requests are not accepted.
- [Security](https://github.com/nelomr/nolishido/blob/main/SECURITY.md): how to report a vulnerability.

## Licence

[MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE); see also
[NOTICE](https://github.com/nelomr/nolishido/blob/main/NOTICE).
