// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Contrast ratio of WCAG 2.2 between colour tokens, with the values the token file sets on the root.
import { readPackageStyles, TOKEN_FILE } from "./package-styles.ts";

/** A colour drawn on another one, each named as its token without the `--color-` prefix. */
export type ColourPair = readonly [colour: string, on: string];

const SIX_DIGITS = /^#[\da-f]{6}$/i;

const rootColours = (): ReadonlyMap<string, string> =>
  new Map(
    readPackageStyles()
      .declarations.filter(
        ({ file, selector, conditions }) =>
          file === TOKEN_FILE && selector === ":root" && conditions.length === 0,
      )
      .map(({ property, value }) => [property, value]),
  );

const linear = (channel: number): number => {
  const share = channel / 255;
  return share <= 0.04045 ? share / 12.92 : ((share + 0.055) / 1.055) ** 2.4;
};

const luminance = (colours: ReadonlyMap<string, string>, name: string): number => {
  const value = colours.get(`--color-${name}`);
  if (value === undefined || !SIX_DIGITS.test(value)) {
    throw new Error(`--color-${name} is not a six-digit colour of the token file: ${value}`);
  }
  const channel = (start: number): number =>
    linear(Number.parseInt(value.slice(start, start + 2), 16));
  return 0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5);
};

/** The pairs under the minimum ratio, each as `colour on colour: ratio`. */
export const pairsBelow = (minimum: number, pairs: readonly ColourPair[]): string[] => {
  const colours = rootColours();
  return pairs.flatMap(([colour, on]) => {
    const [darker, lighter] = [luminance(colours, colour), luminance(colours, on)].toSorted(
      (one, other) => one - other,
    );
    const ratio = ((lighter ?? 0) + 0.05) / ((darker ?? 0) + 0.05);
    return ratio < minimum ? [`${colour} on ${on}: ${ratio.toFixed(2)}:1`] : [];
  });
};
