// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { existsSync, readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { expect, test } from "vite-plus/test";
import { compileStyle } from "vue/compiler-sfc";

import { fileSha256, RECORDED_FONTS } from "./recorded-fonts.ts";

/** The stylesheet that apps import. */
const PUBLIC_SHEET = fileURLToPath(new URL("../src/styles/styles.css", import.meta.url));

const SOURCE_URL = /^url\(\s*["']?([^"')]+)["']?\s*\)/i;

interface FontFace {
  readonly family: string;
  /** The SHA-256 of each source that is a file of the package; any other source as it is written. */
  readonly sources: readonly string[];
  readonly weight: string;
  readonly display: string;
}

const sourceOf = (sheet: string, written: string): string => {
  const address = SOURCE_URL.exec(written)?.[1];
  if (address === undefined) {
    return written;
  }
  const file = resolve(dirname(sheet), address);
  return existsSync(file) ? fileSha256(file) : written;
};

/** The path of an `@import`, written as a string or as a `url()`. */
const importedPath = (params: string): string =>
  params
    .replace(/^url\(/i, "")
    .replace(/\)$/, "")
    .replaceAll(/["']/g, "")
    .trim();

/** The faces an app gets with a stylesheet and what it imports, and each import that is no file. */
const fontsOf = (sheet: string): { faces: FontFace[]; unread: string[] } => {
  if (!existsSync(sheet)) {
    return { faces: [], unread: [sheet] };
  }
  const source = readFileSync(sheet, "utf8");
  const { rawResult } = compileStyle({ source, filename: sheet, id: "font-files" });
  const faces: FontFace[] = [];
  const unread: string[] = [];
  rawResult?.root.walkAtRules((rule) => {
    if (rule.name === "import") {
      const imported = fontsOf(resolve(dirname(sheet), importedPath(rule.params)));
      faces.push(...imported.faces);
      unread.push(...imported.unread);
    }
    if (rule.name === "font-face") {
      const values = new Map<string, string>();
      rule.walkDecls((declaration) => {
        values.set(declaration.prop, declaration.value);
      });
      faces.push({
        family: (values.get("font-family") ?? "").replaceAll(/["']/g, ""),
        sources: (values.get("src") ?? "")
          .split(",")
          .map((written) => sourceOf(sheet, written.trim())),
        weight: values.get("font-weight") ?? "",
        display: values.get("font-display") ?? "",
      });
    }
  });
  return { faces, unread };
};

test("Font files are the official ones", () => {
  const { faces, unread } = fontsOf(PUBLIC_SHEET);

  expect({
    faces: faces.toSorted((one, other) => one.family.localeCompare(other.family)),
    unread,
  }).toEqual({
    faces: RECORDED_FONTS.map(({ family, sha256 }) => ({
      family,
      sources: [sha256],
      weight: "200 800",
      display: "swap",
    })),
    unread: [],
  });
});
