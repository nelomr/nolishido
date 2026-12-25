// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { execFileSync } from "node:child_process";
import { globSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { expect, test } from "vite-plus/test";

import { fileSha256, RECORDED_FONTS } from "./recorded-fonts.ts";

const PACKAGE = fileURLToPath(new URL("../", import.meta.url));
const NOTICES = "THIRD-PARTY-NOTICES.md";

const FONT_FILE = /^fonts\/[^/]+\.woff2$/;
const FONT_LICENCE = /^fonts\/[^/]+OFL\.txt$/;
const TEST_SOURCE = /\.(?:test|spec)\.ts$/;

/** The licence that the fonts are under, in the ways its name and version are usually written. */
const OFL_1_1 = /(?:OFL[ -]|Open Font License,? (?:Version )?)1\.1/i;

/** The copyright line of each set of icons, and the sentences that make each licence text. */
const ICON_NOTICE = [
  "Copyright (c) 2026 Lucide Icons and Contributors",
  "Permission to use, copy, modify, and/or distribute this software for any purpose with or without fee is hereby granted, provided that the above copyright notice and this permission notice appear in all copies.",
  "THE AUTHOR DISCLAIMS ALL WARRANTIES",
  "Copyright (c) 2013-present Cole Bemis",
  "Permission is hereby granted, free of charge, to any person obtaining a copy of this software",
  "The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.",
  "WITHOUT WARRANTY OF ANY KIND",
];

interface PackReport {
  readonly files: readonly { readonly path: string }[];
}

const isPackReport = (value: unknown): value is PackReport =>
  typeof value === "object" && value !== null && "files" in value && Array.isArray(value.files);

/** The files that npm would receive, as paths from the root of the package. */
const packedFiles = (): string[] => {
  const output = execFileSync("pnpm", ["pack", "--dry-run", "--json"], {
    cwd: PACKAGE,
    encoding: "utf8",
  });
  const report: unknown = JSON.parse(output);
  if (!isPackReport(report)) {
    throw new Error(`pnpm pack reports no list of files: ${output}`);
  }
  return report.files.map(({ path }) => path);
};

/** The scripts, components and stylesheets of the package, without any test among them. */
const sourceFiles = (): string[] =>
  globSync("src/**/*.{ts,vue,css}", { cwd: PACKAGE })
    .map((path) => path.replaceAll("\\", "/"))
    .filter((path) => !TEST_SOURCE.test(path));

/** The declaration that the build writes for each script and component. */
const declarationFiles = (): string[] =>
  sourceFiles()
    .filter((path) => !path.endsWith(".css"))
    .map((path) => path.replace(/^src\//, "dist/").replace(/(?:\.ts|(\.vue))$/, "$1.d.ts"));

/**
 * Packing builds the declarations first. It is done once, outside the tests, so that the time limit of
 * a test is not spent on that build.
 */
const PACKED = packedFiles();

/** A font and its licence are told by their kind and folder, not by their name. */
const kindOf = (path: string): string => {
  if (FONT_FILE.test(path)) {
    return "a font";
  }
  return FONT_LICENCE.test(path) ? "a font licence" : path;
};

test("Files that npm receives", () => {
  const received = PACKED.map(kindOf);

  expect(received.toSorted()).toEqual(
    [
      ...sourceFiles(),
      ...declarationFiles(),
      ...RECORDED_FONTS.map(() => "a font"),
      ...RECORDED_FONTS.map(() => "a font licence"),
      NOTICES,
      "README.md",
      "LICENSE",
      "package.json",
    ].toSorted(),
  );
});

test("Each third-party work has its notice", () => {
  const notices = PACKED.includes(NOTICES) ? readFileSync(join(PACKAGE, NOTICES), "utf8") : "";
  // Line breaks and quote marks of Markdown do not change what a licence says.
  const text = notices.replaceAll(/^[ \t]*>[ \t]?/gm, "").replaceAll(/\s+/g, " ");

  const ofEachFont = RECORDED_FONTS.flatMap(
    ({ family, repository, commit, originalPath, sha256 }) => [
      family,
      // Not followed by more of a name: one repository name is the start of the other.
      new RegExp(`${repository}(?![-\\w])`),
      commit,
      originalPath,
      sha256,
    ],
  );
  const missing = [...ofEachFont, OFL_1_1, ...ICON_NOTICE].filter((expected) =>
    typeof expected === "string" ? !text.includes(expected) : !expected.test(text),
  );

  // The unchanged licence file of each font holds its OFL text and its copyright line.
  const fontLicences = PACKED.filter((path) => FONT_LICENCE.test(path)).map((path) =>
    fileSha256(join(PACKAGE, path)),
  );

  expect({ missing: missing.map(String), fontLicences: fontLicences.toSorted() }).toEqual({
    missing: [],
    fontLicences: RECORDED_FONTS.map(({ oflSha256 }) => oflSha256).toSorted(),
  });
});
