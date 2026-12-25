// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { readPackageStyles, type StyleDeclaration, TOKEN_FILE } from "./package-styles.ts";
import { writtenColours, writtenTimes } from "./written-values.ts";

const ROOT_SELECTORS = new Set([":root", "html"]);

const propertiesRead = (value: string): string[] =>
  [...value.matchAll(/var\(\s*(--[^\s,)]+)/gi)].map((match) => match[1] ?? "");

/** Each value written outside the token file, as `file: property: value`. */
const outsideTheTokens = (search: (declaration: StyleDeclaration) => string[]): string[] =>
  readPackageStyles()
    .declarations.filter(({ file }) => file !== TOKEN_FILE)
    .flatMap((declaration) =>
      search(declaration).map((found) => `${declaration.file}: ${declaration.property}: ${found}`),
    );

test("Component names a token that exists", () => {
  const { declarations } = readPackageStyles();
  const set = new Set(declarations.map(({ property }) => property));

  const unknown = declarations.flatMap(({ file, value }) =>
    propertiesRead(value)
      .filter((name) => !set.has(name))
      .map((name) => `${file}: ${name}`),
  );

  expect(unknown).toEqual([]);
});

test("Fixed colour in a component is refused", () => {
  expect(outsideTheTokens(writtenColours)).toEqual([]);
});

test("Grey of the system only in forced colours", () => {
  const outside: StyleDeclaration = {
    file: "molecules/shelf.vue",
    selector: ".shelf--off",
    conditions: [],
    layer: "nolishido.components",
    property: "color",
    value: "GrayText",
  };
  const forced = { ...outside, conditions: ["@media (forced-colors: active)"] };

  expect({ outside: writtenColours(outside), forced: writtenColours(forced) }).toEqual({
    outside: ["GrayText"],
    forced: [],
  });
});

test("Fixed duration in a component is refused", () => {
  expect(outsideTheTokens(writtenTimes)).toEqual([]);
});

test("System in dark mode", () => {
  const { declarations, atRules } = readPackageStyles();
  const schemes = declarations.filter(({ property }) => property === "color-scheme");
  const onTheRoot = schemes.filter(
    ({ selector, conditions }) => ROOT_SELECTORS.has(selector) && conditions.length === 0,
  );

  expect({
    onTheRoot: [...new Set(onTheRoot.map(({ value }) => value))],
    anywhere: [...new Set(schemes.map(({ value }) => value))],
    darkPreference: atRules.filter((rule) => rule.includes("prefers-color-scheme")),
  }).toEqual({ onTheRoot: ["light"], anywhere: ["light"], darkPreference: [] });
});
