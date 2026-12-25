// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Boundary terms of this repository: a table, no logic.
import type { BoundaryTerms } from "./scan.ts";

export const CORE_BOUNDARY_TERMS: BoundaryTerms = {
  privatePaths: ["apps/pro/", "crates/pro/", "packages/pro/", "verticals/"],
  privateAppNames: ["nolishido-desktop", "@nolishido/desktop", "com.nolishido.app"],
  denylistSha256: [
    "b6fb1832f3687f26524f2f4b9b261bea8550d3ff39eb0a61b7ff2b05281afba7",
    "de7f32aa32f2a5cae375fb2ccc37ba9aa36308911035e2dfdbc96dca8a482907",
    "f775d245bbd5f21eb1b517feea4920de06eda01f0d07ef344174ead23757d867",
    "47ab2a9736794466fb43b5580eadc031197cb5f927d63e249fe569ff9f308122",
    "cc4fdf28383b380f9e08d25cc8f9fb3b65123ceb47895de408d212fb3af72e6c",
    "0e1dcf1ff020cceabf8f4a60a32e814b5b46ee0bb8cd4af5c814e4071bd86a18",
    "615666dae9d3625adaef933e4c1ed0158f657a22c2f570edcd1f7caa68e16413",
    "422747271a119ce7ece4fc95f2a55e9368be7e804e7c2e49f8925fa7eabf311b",
    "587c6e63b3431b15f259c70783e03697ace3dbe67e35a620484351996357bd06",
  ],
  publishedCrates: [
    "nolishido-shell",
    "nolishido-trust",
    "nolishido-updater",
    "nolishido-pack",
    "nolishido-engine",
    "nolishido-https-client",
    "nolishido-plan-executor",
    "nolishido-vault",
    "nolishido-store",
    "nolishido-x402",
  ],
  publishedPackages: ["@nolishido/pack-sdk", "@nolishido/ui"],
  packageLicences: { "@nolishido/ui": "MPL-2.0 AND OFL-1.1 AND ISC AND MIT" },
  repository: "https://github.com/nelomr/nolishido",
  headerExtensions: [".rs", ".ts", ".mts", ".mjs", ".vue"],
  termExcludedPaths: ["scripts/core-boundary/terms.ts"],
};
