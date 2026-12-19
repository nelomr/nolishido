// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Vitest `globalSetup` (design.md "Wasm build" Wiring): builds the pack verifier wasm with
// `build-pack-verifier-wasm.ts` when `packages/core/pack-sdk/wasm/nolishido_pack_bg.wasm` is missing.
import { execFileSync } from "node:child_process";
import { existsSync } from "node:fs";
import { fileURLToPath } from "node:url";

const BINARY = new URL("../packages/core/pack-sdk/wasm/nolishido_pack_bg.wasm", import.meta.url);
const BUILD_SCRIPT = new URL("./build-pack-verifier-wasm.ts", import.meta.url);

export default function setup(): void {
  if (!existsSync(BINARY)) {
    execFileSync(process.execPath, [fileURLToPath(BUILD_SCRIPT)], { stdio: "inherit" });
  }
}
