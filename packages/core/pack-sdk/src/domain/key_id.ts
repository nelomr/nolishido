// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { Digest } from "../ports/digest.ts";

/** The domain separation label that opens the key id input. */
const KEY_ID_LABEL = new TextEncoder().encode("nolishido-key-id-v1");

/** Byte width of a length prefix: an unsigned 64-bit big-endian integer. */
const LENGTH_PREFIX_BYTES = 8;

/**
 * The key id of the raw public key pair (`ed25519PublicKey`, `mlDsa65PublicKey`), as the Rust trust
 * crate's `KeyId::compute`: the lowercase hex of the full 32-byte SHA-256 (through `digest`) of
 * `label || u64be(len(ed25519)) || ed25519 || u64be(len(ml_dsa_65)) || ml_dsa_65`, where `label` is
 * the ASCII `nolishido-key-id-v1` and `u64be` is the byte length as an unsigned 64-bit big-endian
 * integer; Ed25519 first, then ML-DSA-65 (frozen format, design.md "Formats" Key id).
 */
export function keyId(
  ed25519PublicKey: Uint8Array,
  mlDsa65PublicKey: Uint8Array,
  digest: Digest,
): string {
  const keys = [ed25519PublicKey, mlDsa65PublicKey];
  const size = keys.reduce(
    (total, key) => total + LENGTH_PREFIX_BYTES + key.length,
    KEY_ID_LABEL.length,
  );
  const input = new Uint8Array(size);
  const view = new DataView(input.buffer);
  input.set(KEY_ID_LABEL);
  let offset = KEY_ID_LABEL.length;
  for (const key of keys) {
    view.setBigUint64(offset, BigInt(key.length));
    input.set(key, offset + LENGTH_PREFIX_BYTES);
    offset += LENGTH_PREFIX_BYTES + key.length;
  }
  return digest.sha256(input).toHex();
}
