// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** Byte strings of the golden vector files: lowercase hex of whole bytes (design.md "Golden vector files"). */

const LOWERCASE_HEX_DIGITS = /^[0-9a-f]*$/;

/**
 * The bytes `hex` encodes, refused unless it is lowercase hex of whole bytes. The check comes first
 * because `Uint8Array.fromHex` also accepts uppercase digits.
 */
export function bytesFromLowercaseHex(hex: string): Uint8Array {
  if (!LOWERCASE_HEX_DIGITS.test(hex) || hex.length % 2 !== 0) {
    throw new Error(`not lowercase hex of whole bytes: ${JSON.stringify(hex)}`);
  }
  return Uint8Array.fromHex(hex);
}

/** The lowercase hex of `bytes`. */
export function lowercaseHexFromBytes(bytes: Uint8Array): string {
  return bytes.toHex();
}
