// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Decision G101 (G116 item 2): the `node:crypto` host answers `false`, not a throw, when
// `createPublicKey` refuses a raw public key of the wrong length.

import { generateKeyPairSync, sign } from "node:crypto";

import { describe, expect, it } from "vite-plus/test";

import { nodeCryptoHost } from "../src/adapters/node_crypto_host.ts";

const MESSAGE = new TextEncoder().encode("message signed by the test key");

/** A raw public key one byte short, with a valid signature over `MESSAGE` by its full key. */
function truncatedKeyAndSignature(asymmetricKeyType: "ed25519" | "ml-dsa-65"): {
  readonly publicKey: Uint8Array;
  readonly signature: Uint8Array;
} {
  const { publicKey, privateKey } =
    asymmetricKeyType === "ed25519"
      ? generateKeyPairSync("ed25519")
      : generateKeyPairSync("ml-dsa-65");
  const raw = new Uint8Array(publicKey.export({ format: "raw-public" }));
  return {
    publicKey: raw.subarray(0, raw.length - 1),
    signature: new Uint8Array(sign(null, MESSAGE, privateKey)),
  };
}

describe("Node crypto host refuses a wrong-length raw key", () => {
  it("Wrong-length raw public key answers false for each algorithm", () => {
    const ed25519 = truncatedKeyAndSignature("ed25519");
    const mlDsa65 = truncatedKeyAndSignature("ml-dsa-65");

    expect({
      ed25519: nodeCryptoHost.verifyEd25519(ed25519.publicKey, MESSAGE, ed25519.signature),
      mlDsa65: nodeCryptoHost.verifyMlDsa65(mlDsa65.publicKey, MESSAGE, mlDsa65.signature),
    }).toEqual({ ed25519: false, mlDsa65: false });
  });
});
