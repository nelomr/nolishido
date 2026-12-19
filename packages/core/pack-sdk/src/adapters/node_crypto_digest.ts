// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { createHash } from "node:crypto";

import type { Digest } from "../ports/digest.ts";

/** The `Digest` port on native Node 26 `node:crypto` (`createHash("sha256")`). */
export const nodeCryptoDigest: Digest = {
  sha256(data: Uint8Array): Uint8Array {
    return new Uint8Array(createHash("sha256").update(data).digest());
  },
};
