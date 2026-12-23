// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Mutation areas: calculation and security code only.
// Each area lists the source globs Stryker mutates; Vitest runs the tests that cover them.
export interface MutationArea {
  mutate: string[];
}

export const AREAS: Record<string, MutationArea> = {
  "pack-sdk": { mutate: ["packages/core/pack-sdk/src/**/*.ts"] },
  "error-report": {
    mutate: [
      "apps/core/desktop/src/error-report/error-report.ts",
      "apps/core/desktop/src/error-report/error-place.ts",
    ],
  },
  "release-only": { mutate: ["scripts/release-only/decision.ts"] },
  "core-boundary": { mutate: ["scripts/core-boundary/scan.ts"] },
  "release-guard": { mutate: ["scripts/release-guard/decision.ts"] },
};
