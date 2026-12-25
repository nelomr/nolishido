// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { readPackageStyles, TOKEN_FILE } from "./package-styles.ts";

const TOKENS = "nolishido.tokens";
const BASE = "nolishido.base";
const COMPONENTS = "nolishido.components";

const FONT_FILE = "styles/fonts.css";

/** The layer that the styles of a file go in; a file that is none of these has no place. */
const layerFor = (file: string): string | undefined => {
  if (file.endsWith(".vue")) {
    return COMPONENTS;
  }
  return new Map([
    [TOKEN_FILE, TOKENS],
    ["styles/base.css", BASE],
  ]).get(file);
};

test("Style out of its layer is refused", () => {
  const { declarations, sheets } = readPackageStyles();
  const order = [TOKENS, BASE, COMPONENTS].join(", ");

  const misplaced = declarations
    .filter(({ file }) => file !== FONT_FILE)
    .filter(({ file, layer }) => layer === undefined || layer !== layerFor(file))
    .map(({ file, layer }) => `${file}: ${layer ?? "in no layer"}`);
  const unordered = sheets
    .filter((sheet) => sheet.layered && sheet.order.join(", ") !== order)
    .map(({ file }) => file);

  expect({ misplaced: [...new Set(misplaced)], unordered }).toEqual({
    misplaced: [],
    unordered: [],
  });
});
