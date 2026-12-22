// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/**
 * A copy of `value` when it is bytes, else `value` itself. The wasm glue trusts the `length` member of
 * what it is handed, which an object may define for itself; a copy has only its real length.
 */
export function ownBytes<T>(value: T): T | Uint8Array {
  return value instanceof Uint8Array ? new Uint8Array(value) : value;
}
