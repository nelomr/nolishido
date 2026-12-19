// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** The largest threshold the Rust verifier takes: `u32::MAX`. */
const MAX_THRESHOLD = 4_294_967_295;

/**
 * Whether `threshold` is a signature threshold the wasm verifier can take unchanged: a safe integer
 * from 1 to 4294967295 (`u32`). Any other number would be coerced silently by wasm-bindgen (`>>> 0`:
 * -1 becomes 4294967295, 1.5 becomes 1, 4294967297 becomes 1), so the caller refuses it first
 * (design.md "Pack SDK and golden vectors" Validation API, G104, G111).
 */
export function isSignatureThreshold(threshold: number): boolean {
  return Number.isSafeInteger(threshold) && threshold >= 1 && threshold <= MAX_THRESHOLD;
}
