# @nolishido/pack-sdk

[![npm](https://img.shields.io/npm/v/@nolishido/pack-sdk?style=flat-square)](https://www.npmjs.com/package/@nolishido/pack-sdk)
[![Licence](https://img.shields.io/npm/l/@nolishido/pack-sdk?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)
[![Types included](https://img.shields.io/badge/types-included-blue?style=flat-square)](https://github.com/nelomr/nolishido/tree/main/packages/core/pack-sdk)

## What it is

The publisher's authoring tool for packs. It signs a pack, or any payload under a given payload type,
into the signed envelope the Nolishido verifier reads, with one Ed25519 and one ML-DSA-65 signature per
key, computes the key id each signature is listed under, and validates a signed pack with the Rust
verifier compiled to wasm. It also previews a catalog: the answer and the request of a question type,
with no network. See the pack architecture notes linked below.

## Status

Versions are 0.x: the public API may break in a minor release. `catalog_schema` 1, 2 and 3 are known. A
published format does not change, and a new one gets a new number. The package signs packs, computes key ids,
validates signed packs and previews catalogs. `signPack` does not validate the pack manifest: the payload
bytes are signed as given. Run `validatePack` on the result to check it. `signEnvelope` does not validate
the payload type or the payload either: both are signed as given.

## Design

The envelope signs the exact payload bytes through the DSSE v1 pre-authentication encoding, so nothing
is canonicalised. Each key signs twice, with Ed25519 and ML-DSA-65; the verifier counts a key only when
both signatures are valid. Base64 is standard and padded only, and every signature entry carries its
`alg`. `computeKeyId` hashes the raw public keys of the pair, not a canonical JSON key object as TUF
does, so TUF tools compute other key ids. The reasons and costs: [signatures.md](https://github.com/nelomr/nolishido/blob/main/docs/architecture/signatures.md).

## Install

```sh
pnpm add @nolishido/pack-sdk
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
    console.error(error.code, error.at); // for example "Catalog.Shape line 9, column 11"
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
assemble the envelope. It throws a `TypeError` when a signature is repeated: two entries with the same `alg`
and `keyid`. It has no key-id function: pass the key id computed once with `computeKeyId`.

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
  `Oversized.<MetadataKind>`, `Rollback.<MetadataKind>`, `SeenVersionsUnavailable`, `KeyIdMismatch`,
  `RootMismatch`, `PrimaryRoleMissing.<Role>`, `RegistryUrlNotHttps`, `PrimaryRegistryUrl`,
  `TrustRootNotListed`. `<Role>` is `Root`, `Publishers`, `Registry`, `Release`, `Licence` or `Timestamp`; `<MetadataKind>` is `Root`,
  `PublishersList` or `RegistryIndex`.
- Pack codes: `Malformed.Shape`, `Malformed.Base64`, `UnknownFormatVersion`,
  `MissingSection.<Section>`, `Oversized.Pack`, `Oversized.Asset`, `Oversized.Values`, `Member.<Rule>`,
  `Revoked`, `EntryMismatch.<EntryField>`, `PublisherChanged`, `PublisherNotRecorded`, `Rollback`,
  `ApiHostNotAllowed`, `ModuleNotBuiltIn`. `<Section>` is `Identity`, `Catalog`, `Api` or `Disclaimer`;
  `<EntryField>` is `Id`, `Version`, `Size` or `Sha256`. The `Member.` codes are in the table of the
  [rules of the members](https://github.com/nelomr/nolishido/blob/main/docs/architecture/pack.md#rules-of-the-members).
- Catalog codes: `Catalog.<Fault>`, for a fault in the `catalog` of the pack. The `Catalog.` codes are
  in the table under [Refusals](#refusals).

With a `Catalog.` code, `at` says where the fault is. It is a line and column, such as
`line 9, column 11`, counted in the pack manifest you signed, not in the catalog alone. The column
counts bytes. Or it is a JSON Pointer that starts at the catalog, such as `/types/1/topic`. An empty
string means the whole catalog, so test `error.at !== undefined`. The other refusals have no `at`.

A throw that is not a `PackValidationError` (a wasm trap, for example out of memory) means the
verifier itself failed. The call fails closed but gives no typed refusal: treat the pack as refused.

## Previews

A catalog is a JSON file that lists question types. Each type says which inputs it takes, which
request it sends and how its answer reads; the [catalog
format](https://github.com/nelomr/nolishido/blob/main/docs/architecture/catalog-format.md#the-format)
has every member, limit and code. Two functions let you try a catalog before you ship it. They run
the app's own code, compiled to wasm. They send nothing over the network.

- `previewRequest(catalog, { type, inputs })` gives the path and query of the request, with no host.
- `previewAnswer(catalog, { type, language, inputs, response })` gives the answer to a response you
  recorded.

`catalog` and `response` are the bytes of the files (`Uint8Array`). `inputs` is a plain object with a
string for each input. If the catalog does not declare `language`, the answer comes in its first
language.

In this example `catalog.json` has a question type `branch-loans` with the inputs `branch` and `most`.
`response.json` is one response of its API. Use the names of your own catalog.

```ts
import { readFileSync } from "node:fs";

import { PreviewError, previewAnswer, previewRequest } from "@nolishido/pack-sdk";

const catalog = readFileSync("catalog.json");
const inputs = { branch: "central", most: "10.00" };

try {
  console.log(previewRequest(catalog, { type: "branch-loans", inputs }));
  const response = readFileSync("response.json");
  console.log(previewAnswer(catalog, { type: "branch-loans", language: "en", inputs, response }));
} catch (error) {
  if (error instanceof PreviewError) {
    console.error(error.code, error.at, error.input);
  }
  throw error;
}
```

The answer has four members:

- `language`: the language of the answer, as the catalog spells it.
- `refused`: `true` when a refusal rule of the type gave the lines in place of the answer.
- `lines`: each is `{ text }`, or `{ shown, total, from }` when not all rows of a list are shown. `from`
  is `"start"` or `"end"`, and `total` counts the rows received. It has no words, so you choose them.
- `fields`: the paths of the response that the answer of the type reads. A member of an object is
  `penalty.amount`, a member of each row of a list is `loans[].title`, and it is `[].title` when the
  response itself is the list.

### Help and units

A catalog of `catalog_schema` 3 can have two more members. `validatePack` checks them; a preview shows
neither, since they change no answer and no request.

| Member  | Where                  | Write it                                                                              |
| ------- | ---------------------- | ------------------------------------------------------------------------------------- |
| `help`  | A kind or an input     | As a short text that is opened only when needed. Never repeat the description or hint |
| `units` | An input with `counts` | When the number of an amount is not in the whole unit of what it counts               |

```json
"help": { "en": "It is under the bar code on the back." },
"units": [{ "of": "serial", "name": { "en": "volumes" } }]
```

Here `serial` is a kind of the catalog: an amount that counts a value of it is in volumes. No number is
converted. The [catalog
format](https://github.com/nelomr/nolishido/blob/main/docs/architecture/catalog-format.md#help-and-units)
has the rules, the limits and a longer example.

### Refusals

A refused preview throws a `PreviewError`. Its `code` is stable.

`at` is there when the fault is in the catalog. It is one of two things:

- A line and column, such as `line 3, column 14`. Only `Catalog.Shape` gives this. The column counts
  bytes.
- A JSON Pointer (RFC 6901), such as `/types/1/topic`. An empty string means the whole catalog, so test
  `error.at !== undefined`. If a key cannot be shown safely, the pointer stops at the object that holds
  it.

`input` is there for `Input.Missing` and `Input.Value`. It is the name of the input. No error holds the
value you gave.

| Code                    | Meaning                                                                                                                |
| ----------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `Catalog.UnknownSchema` | `catalog_schema` is a number this version does not know.                                                               |
| `Catalog.Shape`         | Not a JSON object, or a member is unknown, missing, repeated, misplaced, of another type or out of range.              |
| `Catalog.Language`      | The languages are not a list of distinct tags, or a text does not have exactly them.                                   |
| `Catalog.Text`          | A text is empty, too long, has a character that is not allowed, or has no letter where it needs one.                   |
| `Catalog.Placeholder`   | The placeholders of a text differ from the names of its values.                                                        |
| `Catalog.Id`            | An id or a name is malformed or repeated.                                                                              |
| `Catalog.Reference`     | Something names what the catalog does not declare, or a fixed word is missing.                                         |
| `Catalog.Pattern`       | A pattern uses syntax that is not accepted, or is over its limits.                                                     |
| `Catalog.Kind`          | A kind does not agree with its own range, choices, example or aliases.                                                 |
| `Catalog.Route`         | A route is not safe, or its placeholders are not the path inputs.                                                      |
| `Catalog.Answer`        | A question type is neither answered nor listed only.                                                                   |
| `Catalog.Input`         | An input is not used, is used where it has no meaning, or has a `counts` or a place in `by_order` that it cannot have. |
| `Catalog.Limit`         | The catalog is over a size limit.                                                                                      |
| `Preview.UnknownType`   | The catalog has no question type with this id.                                                                         |
| `Preview.ListedOnly`    | The question type only lists its routes. It has no request and no answer.                                              |
| `Preview.Response`      | The response cannot be read as JSON, or repeats a name in an object.                                                   |
| `Preview.Limit`         | The response has too many values, or the answer is too long.                                                           |
| `Input.Missing`         | A required input was not given.                                                                                        |
| `Input.Unknown`         | A name is not an input of the question type. The error does not repeat it.                                             |
| `Input.Value`           | The value does not fit the input. A value with a lone surrogate never does.                                            |

A preview throws a `TypeError`, and not a `PreviewError`, when `catalog` or `response` is not a
`Uint8Array`, when `type`, `language` or an input value is not a string, or when `inputs` is not a plain
object. The message starts with the name of the argument. Any other error means the wasm itself failed.

A preview reports the first fault only, in this order:

1. The arguments (`TypeError`).
2. The catalog (`Catalog.`).
3. The question type (`Preview.UnknownType`, `Preview.ListedOnly`).
4. The input names (`Input.Unknown`), then each input in the order of the type (`Input.Missing`,
   `Input.Value`).
5. The response and the answer (`Preview.Limit`, `Preview.Response`).

## API

| Export                | Type                                                                                                                                         | Description                                                                                                                                                                                                                                                                                             |
| --------------------- | -------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `signPack`            | `(payload: Uint8Array, keys: readonly [SigningKey, ...SigningKey[]]) => Uint8Array`                                                          | The signed envelope of `payload` as compact UTF-8 JSON: `payloadType` (`application/vnd.nolishido.pack+json`), `payload` and `signatures[{alg, keyid, sig}]` (standard padded base64). Per key, one `ed25519` and one `ml-dsa-65` signature. A repeated signature (a key given twice) is a `TypeError`. |
| `signEnvelope`        | `(payloadType: string, payload: Uint8Array, keys: readonly [SigningKey, ...SigningKey[]]) => Uint8Array`                                     | The signed envelope of `payload` under `payloadType`, both signed as given, in the same format and with the same signatures per key as `signPack`. `signPack` is `signEnvelope` under the pack payload type. A repeated signature (a key given twice) is a `TypeError`.                                 |
| `computeKeyId`        | `(ed25519PublicKey: Uint8Array, mlDsa65PublicKey: Uint8Array) => string`                                                                     | The key id of a key from its raw public keys (Ed25519 32 bytes, ML-DSA-65 1952 bytes): 64 lowercase hex characters.                                                                                                                                                                                     |
| `SigningKey`          | `{ ed25519: KeyObject; mlDsa65: KeyObject }`                                                                                                 | One publisher key: its `node:crypto` Ed25519 and ML-DSA-65 private keys.                                                                                                                                                                                                                                |
| `validatePack`        | `(envelope: Uint8Array, publisherKeys: readonly PublisherKeyPair[], options?: { threshold?: number; host?: Host }) => void`                  | Validates a signed pack envelope with the Rust verifier compiled to wasm. Returns on acceptance, throws `PackValidationError` on refusal. `threshold` defaults to 1; `host` defaults to `nodeCryptoHost`, the Node `node:crypto` host.                                                                  |
| `PackValidationError` | `class extends Error` with `readonly code: string` and `readonly at?: string`                                                                | The refusal `validatePack` throws; `code` is the stable error code and `at` the place of a fault in the catalog (see Validation).                                                                                                                                                                       |
| `Host`                | `{ verifyEd25519(publicKey, message, signature): boolean; verifyMlDsa65(publicKey, message, signature): boolean; sha256(data): Uint8Array }` | The synchronous cryptography the verifier calls back into. Only `true` is a valid signature and only a 32-byte `Uint8Array` is a digest; a host that throws or answers anything else fails closed.                                                                                                      |
| `PublisherKeyPair`    | `{ ed25519: Uint8Array; mlDsa65: Uint8Array }`                                                                                               | The raw public keys of one publisher key (32-byte Ed25519, 1952-byte ML-DSA-65).                                                                                                                                                                                                                        |
| `previewAnswer`       | `(catalog: Uint8Array, preview: AnswerRequest) => AnswerPreview`                                                                             | The answer of a question type to a recorded response (see Previews). Throws `PreviewError` on refusal.                                                                                                                                                                                                  |
| `previewRequest`      | `(catalog: Uint8Array, request: Pick<AnswerRequest, "type" \| "inputs">) => string`                                                          | The path and query of the request of a question type. Throws `PreviewError` on refusal.                                                                                                                                                                                                                 |
| `PreviewError`        | `class extends Error` with `readonly code: string`, `readonly at?: string`, `readonly input?: string`                                        | A refused preview. `at` and `input` are there only when there is one.                                                                                                                                                                                                                                   |
| `AnswerRequest`       | `{ type: string; language: string; inputs: Readonly<Record<string, string>>; response: Uint8Array }`                                         | What an answer is previewed from, beside the catalog.                                                                                                                                                                                                                                                   |
| `AnswerPreview`       | `{ language: string; refused: boolean; lines: readonly AnswerLine[]; fields: readonly string[] }`                                            | A previewed answer.                                                                                                                                                                                                                                                                                     |
| `AnswerLine`          | `{ text: string } \| { shown: number; total: number; from: "start" \| "end" }`                                                               | One line of an answer.                                                                                                                                                                                                                                                                                  |

## Stability

See the [semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) and the
[changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Links

- [Repository](https://github.com/nelomr/nolishido)
- [Pack architecture](https://github.com/nelomr/nolishido/blob/main/docs/architecture/pack.md)
- [Catalog format](https://github.com/nelomr/nolishido/blob/main/docs/architecture/catalog-format.md#the-format)
- [Contributing](https://github.com/nelomr/nolishido/blob/main/CONTRIBUTING.md): pull requests are not accepted.
- [Security](https://github.com/nelomr/nolishido/blob/main/SECURITY.md): how to report a vulnerability.
- [Threat model](https://github.com/nelomr/nolishido/blob/main/docs/security/threat-model.md): the host that does the cryptography is trusted with the verdict.

## Licence

[MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE); see also
[NOTICE](https://github.com/nelomr/nolishido/blob/main/NOTICE).
