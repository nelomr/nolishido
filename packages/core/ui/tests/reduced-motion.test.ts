// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { readPackageStyles, type StyleDeclaration, TOKEN_FILE } from "./package-styles.ts";

const REDUCED_MOTION = "@media (prefers-reduced-motion: reduce)";

const appliesWithReducedMotion = ({ file, selector, conditions }: StyleDeclaration): boolean =>
  file === TOKEN_FILE &&
  selector === ":root" &&
  conditions.every((condition) => condition === REDUCED_MOTION);

test("Reduced motion is asked for", () => {
  // The declarations stay in the order of the file, so the last one of a name wins, as on the page.
  const durations = Object.fromEntries(
    readPackageStyles()
      .declarations.filter(appliesWithReducedMotion)
      .filter(({ property }) => property.startsWith("--duration-"))
      .map(({ property, value }) => [property, Number.parseFloat(value)]),
  );

  expect(durations).toEqual({
    "--duration-press": 0,
    "--duration-state": 0,
    "--duration-settle": 0,
  });
});
