# @nolishido/pack-sdk

[![npm](https://img.shields.io/npm/v/@nolishido/pack-sdk?style=flat-square)](https://www.npmjs.com/package/@nolishido/pack-sdk)
[![Licence](https://img.shields.io/npm/l/@nolishido/pack-sdk?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)
[![Types included](https://img.shields.io/badge/types-included-blue?style=flat-square)](https://github.com/nelomr/nolishido/tree/main/packages/core/pack-sdk)

## What it is

The publisher's authoring tool for packs. It signs a pack, or any payload under a given payload type,
into the signed envelope the Nolishido verifier reads, with one Ed25519 and one ML-DSA-65 signature per
key, computes the key id each signature is listed under, and validates a signed pack with the Rust
verifier compiled to wasm. See the pack architecture notes linked below.

## Status

Versions are 0.x: the public API may break in a minor release. The package signs packs, computes key
ids and validates signed packs with the Rust verifier compiled to wasm. `signPack` does not validate
the pack manifest: the payload bytes are signed as given. Run `validatePack` on the result to check
it. `signEnvelope` does not validate the payload type or the payload either: both are signed as given.

## Design

The envelope signs the exact payload bytes through the DSSE v1 pre-authentication encoding, so nothing
is canonicalised. Each key signs twice, with Ed25519 and ML-DSA-65; the verifier counts a key only when
both signatures are valid. Base64 is standard and padded only, and every signature entry carries its
`alg`. `computeKeyId` hashes the raw public keys of the pair, not a canonical JSON key object as TUF
does, so TUF tools compute other key ids. The reasons and costs: [signatures.md](https://github.com/nelomr/nolishido/blob/main/docs/architecture/signatures.md).

## Install

```sh
pnpm add @nolishido/pack-sdk@^0.1.0
```

## Requirements

- Node.js 26 or later: signing, hashing and the default validation host use the native
  `node:crypto` (Ed25519, ML-DSA-65, SHA-256).
- ESM only.
- TypeScript types are included (`dist/index.d.mts`, `dist/envelope.d.mts`). The main entry's types
  import `KeyObject` from `node:crypto`, so TypeScript consumers of it need `@types/node`.
- No runtime dependencies.

## Usage

```ts
import { readFileSync } from "node:fs";

import {
  PackValidationError,
  signPack,
  validatePack,
  type PublisherKeyPair,
  type SigningKey,
} from "@nolishido/pack-sdk";

// Your publisher key: node:crypto private keys, loaded from wherever you keep them.
const key: SigningKey = { ed25519: ed25519PrivateKey, mlDsa65: mlDsa65PrivateKey };

const envelope = signPack(readFileSync("pack.json"), [key]); // Uint8Array, compact UTF-8 JSON

// The raw public keys of the same publisher key (32-byte Ed25519, 1952-byte ML-DSA-65).
const publisherKeys: PublisherKeyPair[] = [
  { ed25519: ed25519PublicKey, mlDsa65: mlDsa65PublicKey },
];

try {
  validatePack(envelope, publisherKeys); // returns on acceptance, throws on refusal
} catch (error) {
  if (error instanceof PackValidationError) {
    console.error(error.code); // for example "Trust.ThresholdNotMet"
  }
  throw error;
}
```

Keys are passed on each call and never stored by the SDK.

`computeKeyId` takes the raw public keys (32-byte Ed25519, 1952-byte ML-DSA-65), not SPKI DER, and
does not check their lengths.

## Envelope subpath

`@nolishido/pack-sdk/envelope` imports no `node:*` module, so it runs on any host with WebCrypto. It
exports `preAuthenticationEncoding(payloadType, payload)`, the DSSE v1 pre-authentication encoding the
signatures cover, and `assembleEnvelope(payloadType, payload, signatures)`, the same synchronous
assembly `signEnvelope` uses: sign the encoding with your own (for example asynchronous) signers, then
assemble the envelope. It has no key-id function: pass the key id computed once with `computeKeyId`.

```ts
import { assembleEnvelope, preAuthenticationEncoding } from "@nolishido/pack-sdk/envelope";

// ed25519Key and mlDsa65Key: WebCrypto private keys; keyid: the key id of the same key.
const encoding = preAuthenticationEncoding(payloadType, payload);
const envelope = assembleEnvelope(payloadType, payload, [
  {
    alg: "ed25519",
    keyid,
    sig: new Uint8Array(await crypto.subtle.sign("Ed25519", ed25519Key, encoding)),
  },
  {
    alg: "ml-dsa-65",
    keyid,
    sig: new Uint8Array(await crypto.subtle.sign("ML-DSA-65", mlDsa65Key, encoding)),
  },
]); // Uint8Array, compact UTF-8 JSON, as signEnvelope emits it
```

## Validation

`validatePack(envelope, publisherKeys, options?)` checks a signed pack envelope against the
publisher's raw public keys. It returns nothing when the pack is accepted and throws a
`PackValidationError` when it is refused. `options.threshold` is the number of publisher keys that
must have signed (default 1; an integer from 1 to 4294967295, otherwise the call is refused with
`Trust.Malformed.Shape`). `options.host` supplies the cryptography the verifier calls back into
(default `nodeCryptoHost`, the Node `node:crypto` host).

The `code` field of a `PackValidationError` is a stable string, exactly as the verifier reports it.
Trust-chain refusals are prefixed `Trust.` followed by the trust code; the other codes are the pack
codes. A code is the error name, then `.` and its reason where it has one.

- Trust codes (after `Trust.`): `Malformed.Shape`, `Malformed.Base64`, `ThresholdNotMet`,
  `RoleThresholdUnreachable`, `WrongPayloadType`, `RootVersionNotNext`, `RoleNotListed.<Role>`,
  `PinMismatch`, `DigestUnavailable`, `PublisherNotListed`, `Expired.<MetadataKind>`,
  `Rollback.<MetadataKind>`, `SeenVersionsUnavailable`, `KeyIdMismatch`, `RootMismatch`,
  `PrimaryRoleMissing.<Role>`, `RegistryUrlNotHttps`, `PrimaryRegistryUrl`, `TrustRootNotListed`.
  `<Role>` is `Root`, `Publishers`, `Registry`, `Release`, `Licence` or `Timestamp`; `<MetadataKind>` is `Root`,
  `PublishersList` or `RegistryIndex`.
- Pack codes: `Malformed.Shape`, `Malformed.Base64`, `UnknownFormatVersion`,
  `MissingSection.<Section>`, `Oversized.Pack`, `Oversized.Asset`, `Revoked`,
  `EntryMismatch.<EntryField>`, `Rollback`, `ApiHostNotAllowed`, `ModuleNotBuiltIn`. `<Section>` is
  `Identity`, `Catalog`, `Api` or `Disclaimer`; `<EntryField>` is `Id`, `Version`, `Size` or `Sha256`.

A throw that is not a `PackValidationError` (a wasm trap, for example out of memory) means the
verifier itself failed. The call fails closed but gives no typed refusal: treat the pack as refused.

## API

| Export                | Type                                                                                                                                         | Description                                                                                                                                                                                                                                  |
| --------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `signPack`            | `(payload: Uint8Array, keys: readonly [SigningKey, ...SigningKey[]]) => Uint8Array`                                                          | The signed envelope of `payload` as compact UTF-8 JSON: `payloadType` (`application/vnd.nolishido.pack+json`), `payload` and `signatures[{alg, keyid, sig}]` (standard padded base64). Per key, one `ed25519` and one `ml-dsa-65` signature. |
| `signEnvelope`        | `(payloadType: string, payload: Uint8Array, keys: readonly [SigningKey, ...SigningKey[]]) => Uint8Array`                                     | The signed envelope of `payload` under `payloadType`, both signed as given, in the same format and with the same signatures per key as `signPack`. `signPack` is `signEnvelope` under the pack payload type.                                 |
| `computeKeyId`        | `(ed25519PublicKey: Uint8Array, mlDsa65PublicKey: Uint8Array) => string`                                                                     | The key id of a key from its raw public keys (Ed25519 32 bytes, ML-DSA-65 1952 bytes): 64 lowercase hex characters.                                                                                                                          |
| `SigningKey`          | `{ ed25519: KeyObject; mlDsa65: KeyObject }`                                                                                                 | One publisher key: its `node:crypto` Ed25519 and ML-DSA-65 private keys.                                                                                                                                                                     |
| `validatePack`        | `(envelope: Uint8Array, publisherKeys: readonly PublisherKeyPair[], options?: { threshold?: number; host?: Host }) => void`                  | Validates a signed pack envelope with the Rust verifier compiled to wasm. Returns on acceptance, throws `PackValidationError` on refusal. `threshold` defaults to 1; `host` defaults to `nodeCryptoHost`, the Node `node:crypto` host.       |
| `PackValidationError` | `class extends Error` with `readonly code: string`                                                                                           | The refusal `validatePack` throws; `code` is the stable error code (see Validation).                                                                                                                                                         |
| `Host`                | `{ verifyEd25519(publicKey, message, signature): boolean; verifyMlDsa65(publicKey, message, signature): boolean; sha256(data): Uint8Array }` | The synchronous cryptography the verifier calls back into. Only `true` is a valid signature and only a 32-byte `Uint8Array` is a digest; a host that throws or answers anything else fails closed.                                           |
| `PublisherKeyPair`    | `{ ed25519: Uint8Array; mlDsa65: Uint8Array }`                                                                                               | The raw public keys of one publisher key (32-byte Ed25519, 1952-byte ML-DSA-65).                                                                                                                                                             |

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
