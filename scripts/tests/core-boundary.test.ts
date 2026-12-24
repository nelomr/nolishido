// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { describe, expect, it } from "vite-plus/test";

import { findingLine } from "../core-boundary/finding-line.ts";
import { type BoundaryTerms, type Finding, scan, type ScanInput } from "../core-boundary/scan.ts";
import { CORE_BOUNDARY_TERMS } from "../core-boundary/terms.ts";

type ScanFile = ScanInput["files"][number];
type ScanCrate = ScanInput["crates"][number];
type ScanPackage = ScanInput["packages"][number];

const REPOSITORY = "https://example.invalid/x/y";
const PRIVATE_PATH = "zone-x/";
const PRIVATE_APP_NAME = "app-x-desktop";
const EXCLUDED_PATH = "tools/term-table.ts";
const TRUST = "nolishido-trust";
const UPDATER = "nolishido-updater";
const PACK = "nolishido-pack";
const ENGINE = "nolishido-engine";
const HTTPS_CLIENT = "nolishido-https-client";
const PLAN_EXECUTOR = "nolishido-plan-executor";
const VAULT = "nolishido-vault";
const STORE = "nolishido-store";
const UI = "@nolishido/ui";
const PACK_SDK = "@nolishido/pack-sdk";
const UI_LICENCE = "MPL-2.0 AND OFL-1.1 AND ISC AND MIT";

const FIXTURE_TERMS: BoundaryTerms = {
  privatePaths: [PRIVATE_PATH, "zone-y/"],
  privateAppNames: [PRIVATE_APP_NAME],
  // sha256("zorblat")
  denylistSha256: ["29d8dff274fdcacb183a4873ccccb32e9490f4f6c7fcb8cd5a92cbda6764e4a4"],
  publishedCrates: ["crate-x"],
  publishedPackages: ["@x/pkg-a"],
  packageLicences: {},
  repository: REPOSITORY,
  headerExtensions: [".rs", ".ts", ".mts", ".mjs", ".vue"],
  termExcludedPaths: [EXCLUDED_PATH],
};

const HEADER_LINES = [
  "SPDX-License-Identifier: MPL-2.0",
  "This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.",
  "If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.",
];

const slashHeader = (lines: readonly string[] = HEADER_LINES): string =>
  lines.map((line) => `// ${line}`).join("\n");

const vueHeader = `<!--\n${HEADER_LINES.map((line) => `  ${line}`).join("\n")}\n-->`;

const cleanFiles = (): ScanFile[] => [
  { path: "README.md", text: "# Core\n\nA neutral core for desktop workstations.\n" },
  { path: "package.json", text: '{\n  "name": "root-x",\n  "private": true\n}\n' },
  { path: "crates/x/src/lib.rs", text: `${slashHeader()}\n\npub fn run() {}\n` },
  { path: "packages/a/src/index.ts", text: `${slashHeader()}\n\nexport const ready = true;\n` },
  { path: "packages/a/src/entry.mts", text: `${slashHeader()}\n\nexport const entry = 1;\n` },
  { path: "packages/a/src/tool.mjs", text: `${slashHeader()}\n\nexport const tool = 2;\n` },
  { path: "packages/a/src/Panel.vue", text: `${vueHeader}\n<template><p>Panel</p></template>\n` },
];

const cleanCrates = (): ScanCrate[] => [
  {
    name: "crate-x",
    publishable: true,
    license: "MPL-2.0",
    repository: REPOSITORY,
    dir: "crates/x",
  },
  { name: "crate-y", publishable: false, license: null, repository: null, dir: "crates/y" },
];

const cleanPackages = (): ScanPackage[] => [
  {
    name: "@x/pkg-a",
    private: false,
    license: "MPL-2.0",
    repositoryUrl: `git+${REPOSITORY}.git`,
    dir: "packages/a",
  },
  { name: "@x/pkg-b", private: true, license: null, repositoryUrl: null, dir: "packages/b" },
];

const cleanTree = (): ScanInput => ({
  terms: FIXTURE_TERMS,
  files: cleanFiles(),
  crates: cleanCrates(),
  packages: cleanPackages(),
  licenses: [
    { dir: "crates/x", sameAsRoot: true },
    { dir: "crates/y", sameAsRoot: false },
    { dir: "packages/a", sameAsRoot: true },
    { dir: "packages/b", sameAsRoot: false },
  ],
});

const withFiles = (...files: ScanFile[]): ScanInput => {
  const tree = cleanTree();
  return { ...tree, files: [...tree.files, ...files] };
};

const withCrate = (name: string, patch: Partial<ScanCrate>): ScanInput => {
  const tree = cleanTree();
  const crates = tree.crates.map((crate) => (crate.name === name ? { ...crate, ...patch } : crate));
  return { ...tree, crates };
};

const withPackage = (name: string, patch: Partial<ScanPackage>): ScanInput => {
  const tree = cleanTree();
  const packages = tree.packages.map((pkg) => (pkg.name === name ? { ...pkg, ...patch } : pkg));
  return { ...tree, packages };
};

const withLicence = (dir: string, sameAsRoot: boolean): ScanInput => {
  const tree = cleanTree();
  const licenses = tree.licenses.map((entry) => (entry.dir === dir ? { dir, sameAsRoot } : entry));
  return { ...tree, licenses };
};

const withPublishedCrates = (publishedCrates: readonly string[]): ScanInput => ({
  ...cleanTree(),
  terms: { ...FIXTURE_TERMS, publishedCrates },
});

describe("No private path in the public tree", () => {
  it("Clean tree passes", () => {
    expect(scan(cleanTree())).toEqual([]);
  });

  it.each([
    {
      label: "first match on a later line",
      text: `# Notes\nSee ${PRIVATE_PATH} for the rest.\nAgain ${PRIVATE_PATH}.\n`,
      line: 2,
    },
    { label: "first match on the first line", text: `See ${PRIVATE_PATH} first.\n`, line: 1 },
  ])("Private path is refused ($label)", ({ text, line }) => {
    const input = withFiles(
      { path: "docs/notes.md", text },
      { path: `${PRIVATE_PATH}clean.md`, text: "# Clean\n" },
    );

    const expected: Finding[] = [
      { path: "docs/notes.md", line, rule: "private-path", term: PRIVATE_PATH },
    ];
    expect(scan(input)).toEqual(expected);
  });

  it("Private app name is refused", () => {
    const input = withFiles({
      path: "config/app.json",
      text: `{\n  "identifier": "${PRIVATE_APP_NAME}"\n}\n`,
    });

    const expected: Finding[] = [
      { path: "config/app.json", line: 2, rule: "private-app-name", term: PRIVATE_APP_NAME },
    ];
    expect(scan(input)).toEqual(expected);
  });
});

describe("No denylisted name in the public tree", () => {
  it.each([
    { label: "lower case", word: "zorblat" },
    { label: "upper case", word: "ZORBLAT" },
    { label: "mixed case", word: "Zorblat" },
  ])("Denylisted word is refused ($label)", ({ word }) => {
    const input = withFiles({
      path: "docs/intro.md",
      text: `# Intro\n\nBuilt for ${word} users.\n`,
    });

    const expected: Finding[] = [{ path: "docs/intro.md", line: 3, rule: "denylisted-name" }];
    expect(scan(input)).toEqual(expected);
  });

  it.each([
    { label: "name first", word: "zorblat-core" },
    { label: "name last", word: "core-zorblat" },
  ])("Denylisted name as part of a hyphenated word is refused ($label)", ({ word }) => {
    const input = withFiles({ path: "docs/parts.md", text: `# Parts\nThe ${word} module.\n` });

    const expected: Finding[] = [{ path: "docs/parts.md", line: 2, rule: "denylisted-name" }];
    expect(scan(input)).toEqual(expected);
  });

  it("Only non-empty parts of a hyphenated word are looked up", () => {
    // sha256(""): an empty part would match it if empty parts were hashed.
    const emptyDigest = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
    const input: ScanInput = {
      ...withFiles({
        path: "docs/dashes.md",
        text: "# Dashes\nA trailing- dash, a --lead and a--b.\n",
      }),
      terms: { ...FIXTURE_TERMS, denylistSha256: [emptyDigest] },
    };

    expect(scan(input)).toEqual([]);
  });

  it("Name inside a longer word is not refused", () => {
    const input = withFiles(
      { path: "docs/longer.md", text: "# Longer\nzorblatware and superzorblat.\n" },
      { path: "docs/word.md", text: "# Word\nzorblat\n" },
    );

    const expected: Finding[] = [{ path: "docs/word.md", line: 2, rule: "denylisted-name" }];
    expect(scan(input)).toEqual(expected);
  });
});

describe("Licence header on every source file", () => {
  it.each([
    {
      label: "without the SPDX line",
      text: `${slashHeader(HEADER_LINES.slice(1))}\n\nfn a() {}\n`,
    },
    {
      label: "without the Exhibit A notice",
      text: `${slashHeader(HEADER_LINES.slice(0, 1))}\n\nfn a() {}\n`,
    },
    {
      label: "with the header past the fifth line",
      text: `//! Docs.\n//! More docs.\n//! Even more.\n${slashHeader()}\n\nfn a() {}\n`,
    },
  ])("Missing header is refused ($label)", ({ text }) => {
    const input = withFiles({ path: "crates/x/src/missing.rs", text });

    const expected: Finding[] = [{ path: "crates/x/src/missing.rs", rule: "licence-header" }];
    expect(scan(input)).toEqual(expected);
  });

  it("Header found in a Vue file", () => {
    const input = withFiles(
      { path: "packages/a/src/Good.vue", text: `${vueHeader}\n<template><p>Good</p></template>\n` },
      { path: "packages/a/src/Bare.vue", text: "<template><p>Bare</p></template>\n" },
    );

    const expected: Finding[] = [{ path: "packages/a/src/Bare.vue", rule: "licence-header" }];
    expect(scan(input)).toEqual(expected);
  });

  it("Header after a shebang is found", () => {
    const shebang = "#!/usr/bin/env node";
    const input = withFiles(
      { path: "tools/run.ts", text: `${shebang}\n${slashHeader()}\n\nconsole.log("run");\n` },
      { path: "tools/bare.ts", text: `${shebang}\nconsole.log("bare");\n` },
    );

    const expected: Finding[] = [{ path: "tools/bare.ts", rule: "licence-header" }];
    expect(scan(input)).toEqual(expected);
  });
});

describe("Licence file in every published package", () => {
  it.each([
    { label: "crate", dir: "crates/x" },
    { label: "npm package", dir: "packages/a" },
  ])("Missing or different package licence is refused ($label)", ({ dir }) => {
    const expected: Finding[] = [{ path: `${dir}/LICENSE`, rule: "package-licence-file" }];
    expect(scan(withLicence(dir, false))).toEqual(expected);
  });
});

describe("Published package set", () => {
  it.each([
    {
      label: "crate",
      input: withCrate("crate-y", { publishable: true }),
      name: "crate-y",
      term: "publish",
    },
    {
      label: "npm package",
      input: withPackage("@x/pkg-b", { private: false }),
      name: "@x/pkg-b",
      term: "private",
    },
  ])("Unexpected publishable package is refused ($label)", ({ input, name, term }) => {
    const expected: Finding[] = [{ path: name, rule: "published-set", term }];
    expect(scan(input)).toEqual(expected);
  });

  it.each([
    {
      label: "crate licence",
      input: withCrate("crate-x", { license: "Apache-2.0" }),
      name: "crate-x",
      term: "license",
      required: "MPL-2.0",
    },
    {
      label: "crate repository",
      input: withCrate("crate-x", { repository: "https://example.invalid/x/other" }),
      name: "crate-x",
      term: "repository",
    },
    {
      label: "npm package licence",
      input: withPackage("@x/pkg-a", { license: "ISC" }),
      name: "@x/pkg-a",
      term: "license",
      required: "MPL-2.0",
    },
    {
      label: "crate repository missing",
      input: withCrate("crate-x", { repository: null }),
      name: "crate-x",
      term: "repository",
    },
    {
      label: "npm package repository",
      input: withPackage("@x/pkg-a", { repositoryUrl: "git+https://example.invalid/x/other.git" }),
      name: "@x/pkg-a",
      term: "repository",
    },
    {
      label: "npm package repository with git+ not leading",
      input: withPackage("@x/pkg-a", { repositoryUrl: "https://example.invalid/x/git+y" }),
      name: "@x/pkg-a",
      term: "repository",
    },
    {
      label: "npm package repository with .git not trailing",
      input: withPackage("@x/pkg-a", { repositoryUrl: "https://example.invalid.git/x/y" }),
      name: "@x/pkg-a",
      term: "repository",
    },
    {
      label: "set name absent from the workspace",
      input: withPublishedCrates(["crate-x", "crate-z"]),
      name: "crate-z",
      term: "membership",
    },
    {
      label: "set crate not publishable",
      input: withCrate("crate-x", { publishable: false }),
      name: "crate-x",
      term: "membership",
    },
  ])(
    "Published package with wrong metadata is refused ($label)",
    ({ input, name, term, required }) => {
      const declares = required === undefined ? {} : { expected: required };
      const expected: Finding[] = [{ path: name, rule: "published-set", term, ...declares }];
      expect(scan(input)).toEqual(expected);
    },
  );

  it.each([
    {
      label: "every licence it carries",
      name: UI,
      license: UI_LICENCE,
      terms: [],
      required: UI_LICENCE,
    },
    {
      label: "only its own licence",
      name: UI,
      license: "MPL-2.0",
      terms: ["license"],
      required: UI_LICENCE,
    },
    {
      label: "one carried licence left out",
      name: UI,
      license: "MPL-2.0 AND OFL-1.1 AND ISC",
      terms: ["license"],
      required: UI_LICENCE,
    },
    {
      label: "package that carries none",
      name: PACK_SDK,
      license: UI_LICENCE,
      terms: ["license"],
      required: "MPL-2.0",
    },
  ])(
    "Package that carries third-party works declares their licences ($label)",
    ({ name, license, terms, required }) => {
      const dir = "packages/core/a";
      const input: ScanInput = {
        terms: CORE_BOUNDARY_TERMS,
        files: [],
        crates: [],
        packages: [
          {
            name,
            private: false,
            license,
            repositoryUrl: "git+https://github.com/nelomr/nolishido.git",
            dir,
          },
        ],
        licenses: [{ dir, sameAsRoot: true }],
      };

      const named = scan(input).filter((finding) => finding.path === name);

      const expected: Finding[] = terms.map((term) => ({
        path: name,
        rule: "published-set",
        term,
        expected: required,
      }));
      expect(named).toEqual(expected);
    },
  );

  it("Trust and updater crates are in the published set", () => {
    const repository = "https://github.com/nelomr/nolishido";
    const crates: ScanCrate[] = [
      { name: TRUST, publishable: true, license: "MPL-2.0", repository, dir: "crates/core/trust" },
      {
        name: UPDATER,
        publishable: true,
        license: "MPL-2.0",
        repository,
        dir: "crates/core/updater",
      },
    ];
    const input: ScanInput = {
      terms: CORE_BOUNDARY_TERMS,
      files: [],
      crates,
      packages: [],
      licenses: crates.map((crate) => ({ dir: crate.dir, sameAsRoot: true })),
    };

    const named = scan(input).filter((finding) => [TRUST, UPDATER].includes(finding.path));

    expect(named).toEqual([]);
  });

  it("Pack and engine crates are in the published set", () => {
    const repository = "https://github.com/nelomr/nolishido";
    const crates: ScanCrate[] = [
      { name: PACK, publishable: true, license: "MPL-2.0", repository, dir: "crates/core/pack" },
      {
        name: ENGINE,
        publishable: true,
        license: "MPL-2.0",
        repository,
        dir: "crates/core/engine",
      },
    ];
    const input: ScanInput = {
      terms: CORE_BOUNDARY_TERMS,
      files: [],
      crates,
      packages: [],
      licenses: crates.map((crate) => ({ dir: crate.dir, sameAsRoot: true })),
    };

    const named = scan(input).filter((finding) => [PACK, ENGINE].includes(finding.path));

    expect(named).toEqual([]);
  });

  it("HTTPS client and plan executor crates are in the published set", () => {
    const repository = "https://github.com/nelomr/nolishido";
    const crates: ScanCrate[] = [
      {
        name: HTTPS_CLIENT,
        publishable: true,
        license: "MPL-2.0",
        repository,
        dir: "crates/core/https-client",
      },
      {
        name: PLAN_EXECUTOR,
        publishable: true,
        license: "MPL-2.0",
        repository,
        dir: "crates/core/plan-executor",
      },
    ];
    const input: ScanInput = {
      terms: CORE_BOUNDARY_TERMS,
      files: [],
      crates,
      packages: [],
      licenses: crates.map((crate) => ({ dir: crate.dir, sameAsRoot: true })),
    };

    const named = scan(input).filter((finding) =>
      [HTTPS_CLIENT, PLAN_EXECUTOR].includes(finding.path),
    );

    expect(named).toEqual([]);
  });

  it("Vault and store crates are in the published set", () => {
    const repository = "https://github.com/nelomr/nolishido";
    const crates: ScanCrate[] = [
      { name: VAULT, publishable: true, license: "MPL-2.0", repository, dir: "crates/core/vault" },
      { name: STORE, publishable: true, license: "MPL-2.0", repository, dir: "crates/core/store" },
    ];
    const input: ScanInput = {
      terms: CORE_BOUNDARY_TERMS,
      files: [],
      crates,
      packages: [],
      licenses: crates.map((crate) => ({ dir: crate.dir, sameAsRoot: true })),
    };

    const named = scan(input).filter((finding) => [VAULT, STORE].includes(finding.path));

    expect(named).toEqual([]);
  });
});

describe("Excluded paths of the term table", () => {
  it("Term rules skip excluded paths but the licence header does not", () => {
    const input = withFiles({
      path: EXCLUDED_PATH,
      text: `export const TERMS = ["${PRIVATE_PATH}", "${PRIVATE_APP_NAME}", "zorblat"];\n`,
    });

    const expected: Finding[] = [{ path: EXCLUDED_PATH, rule: "licence-header" }];
    expect(scan(input)).toEqual(expected);
  });
});

describe("Finding output", () => {
  it("One finding per path, rule, term and line, sorted by path, line, rule and term", () => {
    const tree = withCrate("crate-x", {
      publishable: false,
      license: "Apache-2.0",
      repository: "https://example.invalid/x/other",
    });
    const input: ScanInput = {
      ...tree,
      files: [
        ...tree.files,
        { path: "crates/x/src/bare.rs", text: "pub fn zorblat() {}\n" },
        {
          path: "docs/b.md",
          text: `# B\nUses zone-y/ here.\nUses ${PRIVATE_PATH}, ${PRIVATE_APP_NAME} and zorblat.\nzorblat again.\n`,
        },
        { path: "docs/a.md", text: "# A\nzorblat\n" },
      ],
    };

    const expected: Finding[] = [
      { path: "crate-x", rule: "published-set", term: "license", expected: "MPL-2.0" },
      { path: "crate-x", rule: "published-set", term: "membership" },
      { path: "crate-x", rule: "published-set", term: "repository" },
      { path: "crates/x/src/bare.rs", rule: "licence-header" },
      { path: "crates/x/src/bare.rs", line: 1, rule: "denylisted-name" },
      { path: "docs/a.md", line: 2, rule: "denylisted-name" },
      { path: "docs/b.md", line: 2, rule: "private-path", term: "zone-y/" },
      { path: "docs/b.md", line: 3, rule: "denylisted-name" },
      { path: "docs/b.md", line: 3, rule: "private-app-name", term: PRIVATE_APP_NAME },
      { path: "docs/b.md", line: 3, rule: "private-path", term: PRIVATE_PATH },
      { path: "docs/b.md", line: 4, rule: "denylisted-name" },
    ];
    expect(scan(input)).toEqual(expected);
  });

  it("Licence finding prints the expected expression", () => {
    const finding: Finding = {
      path: UI,
      rule: "published-set",
      term: "license",
      expected: UI_LICENCE,
    };

    expect(findingLine(finding)).toMatch(
      /^@nolishido\/ui published-set license .*MPL-2\.0 AND OFL-1\.1 AND ISC AND MIT\n$/,
    );
  });

  it("Finding with no expected expression prints its path, line, rule and term", () => {
    const printed = [
      findingLine({ path: "docs/b.md", line: 2, rule: "private-path", term: "zone-y/" }),
      findingLine({ path: "crates/x/src/bare.rs", rule: "licence-header" }),
    ];

    expect(printed).toEqual([
      "docs/b.md:2 private-path zone-y/\n",
      "crates/x/src/bare.rs licence-header\n",
    ]);
  });
});
