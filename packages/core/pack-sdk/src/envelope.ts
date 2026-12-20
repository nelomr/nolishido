// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The host-agnostic entry `@nolishido/pack-sdk/envelope`: no `node:*` import, so any host with
// WebCrypto signs the pre-authentication encoding itself and assembles the envelope.

export { assembleEnvelope, type EnvelopeSignature } from "./domain/envelope_assembly.ts";
export { preAuthenticationEncoding } from "./domain/pae.ts";
