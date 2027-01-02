// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// What the types that the package publishes ask of an app: the declarations are written as the build
// writes them, and read from the entry to each one that they take.
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

import ts from "typescript";
import { expect, test } from "vite-plus/test";

const PACKAGE = fileURLToPath(new URL("../", import.meta.url));

/** What one declaration takes: the modules that it imports and the types that it refers to. */
const takenBy = (file: string): string[] => {
  const { importedFiles, typeReferenceDirectives } = ts.preProcessFile(
    readFileSync(file, "utf8"),
    true,
    true,
  );
  return [...importedFiles, ...typeReferenceDirectives].map(({ fileName }) => fileName);
};

const declarationOf = (from: string, specifier: string): string =>
  `${join(dirname(from), specifier).replace(/(?:\.d)?\.ts$/, "")}.d.ts`;

/** The declarations that the entry leads to, and the packages that any of them takes. */
const followed = (folder: string): { read: string[]; packages: string[] } => {
  const read = new Set([join(folder, "index.d.ts")]);
  const packages = new Set<string>();
  // A set gives also what is added while it is gone through, and each only once.
  for (const file of read) {
    for (const specifier of takenBy(file)) {
      if (specifier.startsWith(".")) {
        read.add(declarationOf(file, specifier));
      } else {
        packages.add(specifier);
      }
    }
  }
  return {
    read: [...read].map((file) => relative(folder, file).replaceAll("\\", "/")),
    packages: [...packages].toSorted(),
  };
};

const CONSUMER = 'import { FieldGrid } from "./index";\nexport const used = FieldGrid;\n';

/** What an editor shows of the `FieldGrid` that an app imports: struck through, and what it says. */
const shownInAnEditor = (folder: string): { struck: boolean; says: string } => {
  const consumer = join(folder, "consumer.ts");
  writeFileSync(consumer, CONSUMER);
  const service = ts.createLanguageService({
    getCompilationSettings: () => ({
      module: ts.ModuleKind.ESNext,
      moduleResolution: ts.ModuleResolutionKind.Bundler,
    }),
    getScriptFileNames: () => [consumer],
    getScriptVersion: () => "0",
    getScriptSnapshot: (file) => {
      const text = ts.sys.readFile(file);
      return text === undefined ? undefined : ts.ScriptSnapshot.fromString(text);
    },
    getCurrentDirectory: () => folder,
    getDefaultLibFileName: (options) => ts.getDefaultLibFilePath(options),
    fileExists: (file) => ts.sys.fileExists(file),
    readFile: (file) => ts.sys.readFile(file),
  });
  const tags = service.getQuickInfoAtPosition(consumer, CONSUMER.lastIndexOf("FieldGrid"))?.tags;
  return {
    struck: service
      .getSuggestionDiagnostics(consumer)
      .some(({ reportsDeprecated }) => reportsDeprecated !== undefined),
    says: (tags ?? [])
      .filter(({ name }) => name === "deprecated")
      .map(({ text }) => ts.displayPartsToString(text))
      .join(" "),
  };
};

interface Published extends ReturnType<typeof followed> {
  readonly fieldGrid: ReturnType<typeof shownInAnEditor>;
}

/** Written once, outside the test, so that its time limit is not spent on it; and not into `dist`. */
const writtenAndFollowed = (): Published => {
  const folder = mkdtempSync(join(tmpdir(), "ui-declarations-"));
  try {
    execFileSync(
      "pnpm",
      ["exec", "vue-tsc", "-p", "tsconfig.declarations.json", "--outDir", folder],
      { cwd: PACKAGE, encoding: "utf8" },
    );
    return { ...followed(folder), fieldGrid: shownInAnEditor(folder) };
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
};

const PUBLISHED = writtenAndFollowed();

/** The declarations of a table, so that the test cannot pass with nothing read. */
const OF_THE_TABLE = [
  "blocks/table-block.vue.d.ts",
  "blocks/table-columns.d.ts",
  "blocks/table-order.d.ts",
];

test("Types of another package stay inside", () => {
  expect({
    ofTheTable: OF_THE_TABLE.filter((file) => PUBLISHED.read.includes(file)),
    packages: PUBLISHED.packages,
  }).toEqual({ ofTheTable: OF_THE_TABLE, packages: ["vue"] });
});

test("Field grid in an editor", () => {
  const { struck, says } = PUBLISHED.fieldGrid;

  expect({ struck, namesTheRow: says.includes("FieldRow") }).toEqual({
    struck: true,
    namesTheRow: true,
  });
});
