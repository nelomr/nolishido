// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirement "Pack SDK validates packs without registry metadata" (pack-authoring, Gap A): `validatePack` runs the wasm verifier's checks that need no registry or publishers metadata
// (the publisher signature against the caller's raw public keys, `format_version`, unknown members,
// required sections, size limits, the catalog) and refuses with `PackValidationError` carrying the code.
// Requirement "Pack SDK applies the rules of the manifest": so do the number of values of a manifest and
// the rules of its members.

import { generateKeyPairSync, type KeyObject } from "node:crypto";
import { readFileSync } from "node:fs";

import { describe, expect, it } from "vite-plus/test";

import { nodeCryptoHost } from "../src/adapters/node_crypto_host.ts";
import {
  PackValidationError,
  signPack,
  validatePack,
  type Host,
  type PublisherKeyPair,
  type SigningKey,
} from "../src/index.ts";
import { arrayValue, bytes, objectValue, SAMPLE_CATALOG_TEXT } from "./sample_previews.ts";

const SAMPLE_PACK = new URL(
  "../../../../crates/core/pack/tests/golden/sample_pack.json",
  import.meta.url,
);

/** The pack size limit, on the envelope bytes (pack.md "Assets and safety"): 25 MiB. */
const PACK_LIMIT = 26_214_400;

/** The asset size limit, on the decoded bytes (pack.md "Assets and safety"): 5 MiB. */
const ASSET_LIMIT = 5_242_880;

/** Decoded size of each asset of the oversized pack: under the asset limit, 4 MiB. */
const WITHIN_LIMIT_ASSET_SIZE = 4_194_304;

/** The zeros in a list of the theme that bring the sample manifest to 200,001 JSON values outside its
 * catalog: the sample holds 25 of them, and the list is one more. */
const ZEROS_OVER_THE_LIMIT = 199_975;

/** A test publisher key generated in memory: what the SDK signs with and its raw public keys. */
interface TestPublisher {
  readonly signingKey: SigningKey;
  readonly publicKeys: PublisherKeyPair;
}

type Manifest = Record<string, unknown>;

/** What a validation ended in: `accepted`, the `PackValidationError` code, or what else was thrown. */
type ValidationOutcome = string;

function rawPublicKey(publicKey: KeyObject): Uint8Array {
  return new Uint8Array(publicKey.export({ format: "raw-public" }));
}

/** A fresh publisher key pair (never committed). */
function testPublisher(): TestPublisher {
  const ed25519 = generateKeyPairSync("ed25519");
  const mlDsa65 = generateKeyPairSync("ml-dsa-65");
  return {
    signingKey: { ed25519: ed25519.privateKey, mlDsa65: mlDsa65.privateKey },
    publicKeys: {
      ed25519: rawPublicKey(ed25519.publicKey),
      mlDsa65: rawPublicKey(mlDsa65.publicKey),
    },
  };
}

/** The golden sample manifest (`crates/core/pack/tests/golden/sample_pack.json`), a valid pack. */
function sampleManifest(): Manifest {
  const parsed: unknown = JSON.parse(readFileSync(SAMPLE_PACK, "utf8"));
  if (typeof parsed !== "object" || parsed === null || Array.isArray(parsed)) {
    throw new TypeError("sample_pack.json: not a JSON object");
  }
  return { ...parsed };
}

/** The sample catalog in schema 2, with the three reading aids in the first input of its first type. */
function catalogOfSchema2(): Manifest {
  const catalog = objectValue(JSON.parse(SAMPLE_CATALOG_TEXT));
  const [type] = arrayValue(catalog.types);
  const [input] = arrayValue(objectValue(type).inputs);
  Object.assign(objectValue(input), {
    marks: { en: ["at"] },
    only_marked: true,
    not_beside: { en: ["days"] },
  });
  return { ...catalog, catalog_schema: 2 };
}

/** The sample catalog in `schema`, with a help in the kind `branch` and, in the first type, the units of an
 * amount that counts the branch. */
function catalogWithHelpAndUnits(schema: number): Manifest {
  const catalog = objectValue(JSON.parse(SAMPLE_CATALOG_TEXT));
  const [type] = arrayValue(catalog.types);
  const [, amount] = arrayValue(objectValue(type).inputs);
  Object.assign(objectValue(objectValue(catalog.kinds).branch), {
    help: { en: "The name over the door." },
  });
  Object.assign(objectValue(amount), {
    counts: "branch",
    units: [{ of: "branch", name: { en: "bundles" } }, { name: { en: "sheets" } }],
  });
  return { ...catalog, catalog_schema: schema };
}

/** The envelope of `manifest` signed by the SDK with `publisher`'s key. */
function signedEnvelope(manifest: Manifest, publisher: TestPublisher): Uint8Array {
  return signPack(new TextEncoder().encode(JSON.stringify(manifest)), [publisher.signingKey]);
}

/** An asset entry of `decodedSize` bytes, as strict standard base64. */
function asset(decodedSize: number): Manifest {
  return { media_type: "text/plain", data: new Uint8Array(decodedSize).toBase64() };
}

/** How `validatePack` ended for `envelope` against `publisher`'s public keys, with `options`. */
function validationOutcome(
  envelope: Uint8Array,
  publisher: TestPublisher,
  options?: { threshold?: number; host?: Host },
): ValidationOutcome {
  try {
    validatePack(envelope, [publisher.publicKeys], options);
  } catch (error) {
    if (error instanceof PackValidationError) {
      return error.code;
    }
    return `not a PackValidationError: ${error instanceof Error ? error.message : typeof error}`;
  }
  return "accepted";
}

/** The code and the place of the refusal of `envelope`, or `accepted` and no place. */
function codeAndPlace(
  envelope: Uint8Array,
  publisher: TestPublisher,
): { code: string; at: string | undefined } {
  try {
    validatePack(envelope, [publisher.publicKeys]);
  } catch (error) {
    if (error instanceof PackValidationError) {
      return { code: error.code, at: error.at };
    }
    throw error;
  }
  return { code: "accepted", at: undefined };
}

/** The line and the column, both from 1, of the last character of the first `found` in `text`. */
function placeOfTheEndOf(found: string, text: string): string {
  const lines = text.slice(0, text.indexOf(found) + found.length).split("\n");
  return `line ${lines.length}, column ${lines.at(-1)?.length}`;
}

/** A copy of `whole` that says of itself that it holds only one byte. */
function withOwnLengthOfOne(whole: Uint8Array): Uint8Array {
  return Object.defineProperty(new Uint8Array(whole), "length", { value: 1 });
}

/** `envelope` with the first byte of its payload XOR `0x01`, signatures untouched (strict base64). */
function payloadByteAltered(envelope: Uint8Array): Uint8Array {
  const parsed: unknown = JSON.parse(new TextDecoder().decode(envelope));
  if (typeof parsed !== "object" || parsed === null || !("payload" in parsed)) {
    throw new TypeError("envelope: no payload member");
  }
  if (typeof parsed.payload !== "string") {
    throw new TypeError("envelope: payload is not a string");
  }
  const payload = Uint8Array.fromBase64(parsed.payload);
  payload[0] = (payload[0] ?? 0) ^ 0x01;
  return new TextEncoder().encode(JSON.stringify({ ...parsed, payload: payload.toBase64() }));
}

/** The default `node:crypto` host, counting every question the wasm verifier asks it. */
function countingHost(): { host: Host; calls: () => number } {
  let calls = 0;
  const host: Host = {
    verifyEd25519(publicKey, message, signature) {
      calls += 1;
      return nodeCryptoHost.verifyEd25519(publicKey, message, signature);
    },
    verifyMlDsa65(publicKey, message, signature) {
      calls += 1;
      return nodeCryptoHost.verifyMlDsa65(publicKey, message, signature);
    },
    sha256(data) {
      calls += 1;
      return nodeCryptoHost.sha256(data);
    },
  };
  return { host, calls: () => calls };
}

describe("Pack SDK applies the rules of the manifest", () => {
  it("Member that breaks its rule is refused by the SDK", () => {
    const publisher = testPublisher();
    const api = { hosts: ["API.example.org"] };
    const envelope = signedEnvelope({ ...sampleManifest(), api }, publisher);

    expect(codeAndPlace(envelope, publisher)).toStrictEqual({
      code: "Member.ApiHost",
      at: undefined,
    });
  });

  it("Manifest with too many values is refused by the SDK", () => {
    const publisher = testPublisher();
    const theme = { zeros: Array.from({ length: ZEROS_OVER_THE_LIMIT }, () => 0) };
    const envelope = signedEnvelope({ ...sampleManifest(), theme }, publisher);

    expect(validationOutcome(envelope, publisher)).toBe("Oversized.Values");
  });
});

describe("Pack SDK validates packs without registry metadata", () => {
  it("Pack signed by the SDK passes SDK validation", () => {
    const publisher = testPublisher();
    const envelope = signedEnvelope(sampleManifest(), publisher);

    expect(validationOutcome(envelope, publisher)).toBe("accepted");
  });

  it("Tampered pack is refused by the SDK", () => {
    const publisher = testPublisher();
    const envelope = payloadByteAltered(signedEnvelope(sampleManifest(), publisher));

    expect(validationOutcome(envelope, publisher)).toBe("Trust.ThresholdNotMet");
  });

  it("Unknown format version is refused by the SDK", () => {
    const publisher = testPublisher();
    const envelope = signedEnvelope({ ...sampleManifest(), format_version: 2 }, publisher);

    expect(validationOutcome(envelope, publisher)).toBe("UnknownFormatVersion");
  });

  it("Unknown manifest member is refused by the SDK", () => {
    const publisher = testPublisher();
    const envelope = signedEnvelope({ ...sampleManifest(), unexpected: {} }, publisher);

    expect(validationOutcome(envelope, publisher)).toBe("Malformed.Shape");
  });

  it("Missing required section is refused by the SDK", () => {
    const publisher = testPublisher();
    const { disclaimer: _disclaimer, ...withoutDisclaimer } = sampleManifest();
    const envelope = signedEnvelope(withoutDisclaimer, publisher);

    expect(validationOutcome(envelope, publisher)).toBe("MissingSection.Disclaimer");
  });

  it("Oversized pack is refused by the SDK", () => {
    const publisher = testPublisher();
    const assets = Object.fromEntries(
      ["a", "b", "c", "d"].map((name) => [name, asset(WITHIN_LIMIT_ASSET_SIZE)]),
    );
    const envelope = signedEnvelope({ ...sampleManifest(), assets }, publisher);

    expect(envelope.length, "envelope bytes over the pack limit").toBeGreaterThan(PACK_LIMIT);
    expect(validationOutcome(envelope, publisher)).toBe("Oversized.Pack");
  });

  it("Oversized asset is refused by the SDK", () => {
    const publisher = testPublisher();
    const assets = { logo: asset(ASSET_LIMIT + 1) };
    const envelope = signedEnvelope({ ...sampleManifest(), assets }, publisher);

    expect(envelope.length, "envelope bytes within the pack limit").toBeLessThanOrEqual(PACK_LIMIT);
    expect(validationOutcome(envelope, publisher)).toBe("Oversized.Asset");
  });

  it("Invalid threshold is refused", () => {
    const publisher = testPublisher();
    const envelope = signedEnvelope(sampleManifest(), publisher);

    const outcomes = Object.fromEntries(
      [0, -1, 1.5, 4_294_967_297].map((threshold) => {
        const { host, calls } = countingHost();
        const code = validationOutcome(envelope, publisher, { threshold, host });
        return [String(threshold), { code, hostCalls: calls() }];
      }),
    );

    const refusedBeforeTheVerifier = { code: "Trust.Malformed.Shape", hostCalls: 0 };
    expect(outcomes).toEqual({
      "0": refusedBeforeTheVerifier,
      "-1": refusedBeforeTheVerifier,
      "1.5": refusedBeforeTheVerifier,
      "4294967297": refusedBeforeTheVerifier,
    });
  });

  it("Catalog without a schema is refused by the SDK", () => {
    const publisher = testPublisher();
    // On several lines and all ASCII, so the brace that closes the catalog is neither on the first line
    // of the manifest nor where it is in the catalog alone.
    const manifest = JSON.stringify({ ...sampleManifest(), catalog: {} }, null, 2);
    const emptyCatalog = signPack(bytes(manifest), [publisher.signingKey]);
    const catalog = { ...objectValue(JSON.parse(SAMPLE_CATALOG_TEXT)), catalog_schema: 4 };
    const unknownSchema = signedEnvelope({ ...sampleManifest(), catalog }, publisher);

    expect({
      emptyCatalog: codeAndPlace(emptyCatalog, publisher),
      unknownSchema: codeAndPlace(unknownSchema, publisher),
    }).toStrictEqual({
      emptyCatalog: { code: "Catalog.Shape", at: placeOfTheEndOf('"catalog": {}', manifest) },
      unknownSchema: { code: "Catalog.UnknownSchema", at: "/catalog_schema" },
    });
  });

  it("Catalog of schema 2 is accepted by the SDK", () => {
    const publisher = testPublisher();
    const envelope = signedEnvelope(
      { ...sampleManifest(), catalog: catalogOfSchema2() },
      publisher,
    );

    expect(codeAndPlace(envelope, publisher)).toStrictEqual({ code: "accepted", at: undefined });
  });

  it("Catalog of schema 3 is accepted by the SDK", () => {
    const publisher = testPublisher();
    const verdictInSchema = (schema: number) => {
      const manifest = { ...sampleManifest(), catalog: catalogWithHelpAndUnits(schema) };
      return codeAndPlace(signedEnvelope(manifest, publisher), publisher);
    };

    expect({ schema3: verdictInSchema(3), schema2: verdictInSchema(2) }).toStrictEqual({
      schema3: { code: "accepted", at: undefined },
      schema2: { code: "Catalog.Shape", at: "/kinds/branch/help" },
    });
  });

  it("Required module is not judged by the SDK", () => {
    const publisher = testPublisher();
    const manifest = { ...sampleManifest(), required_modules: ["module-of-no-build"] };

    expect(validationOutcome(signedEnvelope(manifest, publisher), publisher)).toBe("accepted");
  });

  // The last of the file: a verifier that believes the length writes past a block of its memory.
  it("Pack and keys with a length of their own", () => {
    const publisher = testPublisher();
    const envelope = signedEnvelope(sampleManifest(), publisher);
    const { signingKey, publicKeys } = publisher;
    const shortEd25519 = { ...publicKeys, ed25519: withOwnLengthOfOne(publicKeys.ed25519) };
    const shortMlDsa65 = { ...publicKeys, mlDsa65: withOwnLengthOfOne(publicKeys.mlDsa65) };

    expect({
      ed25519: validationOutcome(envelope, { signingKey, publicKeys: shortEd25519 }),
      mlDsa65: validationOutcome(envelope, { signingKey, publicKeys: shortMlDsa65 }),
      envelope: validationOutcome(withOwnLengthOfOne(envelope), publisher),
    }).toStrictEqual({ ed25519: "accepted", mlDsa65: "accepted", envelope: "accepted" });
  });
});
