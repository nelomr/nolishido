// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { globSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { expect, test } from "vite-plus/test";
import { parse } from "vue/compiler-sfc";

const SOURCES = fileURLToPath(new URL("../src/", import.meta.url));

/**
 * What a template has at its top, white space aside. Comments are asked for, since a build that
 * keeps one there makes the component a fragment, which takes no listener and no class.
 */
const topOf = (file: string): string[] => {
  const source = readFileSync(join(SOURCES, file), "utf8");
  const { descriptor, errors } = parse(source, {
    filename: file,
    templateParseOptions: { comments: true },
  });
  if (errors.length > 0) {
    throw new Error(`${file}: ${errors.join("; ")}`);
  }
  return (descriptor.template?.ast?.children ?? [])
    .filter((node) => node.type !== 2 || node.content.trim() !== "")
    .map((node) => (node.type === 1 ? "an element" : node.loc.source));
};

test("Component takes the listeners and classes of its parent", () => {
  const without = globSync("**/*.vue", { cwd: SOURCES }).flatMap((file) => {
    const top = topOf(file);
    return top.length === 1 && top[0] === "an element" ? [] : [{ file, top }];
  });

  expect(without).toEqual([]);
});
