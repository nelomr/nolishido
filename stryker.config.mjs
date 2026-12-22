// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// StrykerJS base config: run by area with `pnpm mutate <area>`.
/** @type {import('@stryker-mutator/api/core').PartialStrykerOptions} */
export default {
  testRunner: "vitest",
  // Explicit: Stryker's default plugin glob does not find the runner in pnpm's node_modules layout.
  plugins: ["@stryker-mutator/vitest-runner"],
  incremental: true,
  reporters: ["clear-text", "html", "json"],
  // Rust build output and reports are no part of the sandbox: copying them fills a disk.
  ignorePatterns: ["reports", "target", "mutants.out*"],
  // TypeScript 7 has no JS API: point at a missing tsconfig so Stryker skips its tsconfig rewrite.
  tsconfigFile: "tsconfig.none.json",
  concurrency: 4,
  // Delete the sandbox even when the run fails: the default `true` keeps it after a failure, and an aborted
  // run can leave a multi-GB `.stryker-tmp/`. A killed process still leaves it behind.
  cleanTempDir: "always",
  // Zero surviving mutants; approved equivalents are
  // annotated in the source with `// Stryker disable next-line <mutator>: <reason>`.
  thresholds: { high: 100, low: 100, break: 100 },
};
