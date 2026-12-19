// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/**
 * The DSSE v1 pre-authentication encoding of `payloadType` and `payload`, as the Rust trust crate's
 * `domain/pae.rs`: `"DSSEv1" SP len(type) SP type SP len(body) SP body`, each `len` the ASCII decimal
 * byte length, with the payload type encoded as UTF-8.
 */
export function preAuthenticationEncoding(payloadType: string, payload: Uint8Array): Uint8Array {
  const encoder = new TextEncoder();
  const typeLength = encoder.encode(payloadType).length;
  const header = encoder.encode(`DSSEv1 ${typeLength} ${payloadType} ${payload.length} `);
  const encoding = new Uint8Array(header.length + payload.length);
  encoding.set(header);
  encoding.set(payload, header.length);
  return encoding;
}
