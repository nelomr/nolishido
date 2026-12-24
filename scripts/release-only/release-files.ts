// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Release-file table of this repository.
import type { ReleaseFileTable } from "./decision.ts";

export const RELEASE_FILE_TABLE: ReleaseFileTable = {
  packageJsons: [
    "package.json",
    "apps/core/desktop/package.json",
    "packages/core/pack-sdk/package.json",
    "packages/core/ui/package.json",
  ],
  cargoLockEntries: [
    "nolishido-shell",
    "nolishido-shell-desktop",
    "nolishido-trust",
    "nolishido-pack",
    "nolishido-vault",
    "nolishido-store",
    "nolishido-updater",
    "nolishido-engine",
    "nolishido-https-client",
    "nolishido-plan-executor",
    "nolishido-x402",
  ],
  workspaceDependencies: [
    "nolishido-trust",
    "nolishido-pack",
    "nolishido-engine",
    "nolishido-https-client",
    "nolishido-vault",
  ],
};
