// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// What stops the build of the guide, over small pages held in memory. Each test gives what is
// allowed beside what is not, and expects the faults of the second alone.
import { createHash } from "node:crypto";

import { expect, test } from "vite-plus/test";

import { type BuiltFile, findFaults } from "../page-check/find-faults.ts";

const REPOSITORY = "https://github.com/nelomr/nolishido";

const hashOf = (script: string): string =>
  `'sha256-${createHash("sha256").update(script).digest("base64")}'`;

/** A headers file as the host reads it. */
const headers = (scripts = "", styles = ""): string =>
  `/*\n  Content-Security-Policy: default-src 'none'; script-src 'self' ${scripts}; style-src 'self' ${styles}\n  Referrer-Policy: no-referrer\n`;

const page = (path: string, ...parts: string[]): BuiltFile => ({
  path,
  text: `<!DOCTYPE html><html><head></head><body>${parts.join("\n")}</body></html>`,
});

const sheet = (path: string, text: string): BuiltFile => ({ path, text });

const link = (href: string): string => `<a class="link" href="${href}">to</a>`;

const byPage = <Found extends { readonly page: string }>(faults: readonly Found[]): Found[] =>
  faults.toSorted((first, second) => first.page.localeCompare(second.page));

/** A fault of `path` that names `found`. */
const naming = (path: string, found: string) => ({
  page: path,
  found: expect.stringContaining(found) as unknown,
});

const noFile = (): boolean => false;

test("Page with a broken link is not built, for a page that is not there", () => {
  const pages = [
    page(
      "index.html",
      ...["/", "/start", "/start.html", "start", "/start?from=menu", "/area/"].map(link),
      link("https://vitepress.dev/guide"),
      `<!-- ${link("/commented-out")} -->`,
    ),
    page("start.html"),
    // Relative links are read from the folder of the page.
    page("area/index.html", link("more"), link("../start")),
    page("area/more.html"),
    page("lost.html", link("/start"), link("/gone")),
  ];

  const faults = findFaults(pages, headers(), noFile);

  expect(faults).toEqual([naming("lost.html", "/gone")]);
});

test("Page with a broken link is not built, for a text file that is not there", () => {
  const pages = [
    page("index.html", link("/notices.txt"), link("/gone.txt")),
    sheet("notices.txt", "Licences"),
  ];

  const faults = findFaults(pages, headers(), noFile);

  expect(faults).toEqual([naming("index.html", "/gone.txt")]);
});

test("Page with a broken link is not built, for a part of a page that was renamed", () => {
  const pages = [
    page(
      "index.html",
      `<h2 id="top">Top</h2><h2 id="q&amp;a">Questions</h2>`,
      ...["#top", "#q&amp;a", "/start#build", "/start.html#build", "/start#caf%C3%A9"].map(link),
    ),
    page("start.html", `<h2 id="build">Build</h2><h2 id="café">Café</h2>`),
    // Each of these parts exists, but in another page than the one the link leads to.
    page("away.html", link("/start#top")),
    page("here.html", `<h2 id="setup">Setup</h2>`, link("#setup"), link("#build")),
  ];

  const faults = findFaults(pages, headers(), noFile);

  expect(byPage(faults)).toEqual([naming("away.html", "#top"), naming("here.html", "#build")]);
});

test("Page with a broken link is not built, for a file that the repository does not have", () => {
  const tree = new Set(["README.md", "apps/core/guide"]);
  const pages = [
    page(
      "index.html",
      link(`${REPOSITORY}/blob/main/README.md`),
      link(`${REPOSITORY}/blob/main/README.md#usage`),
      link(`${REPOSITORY}/tree/main/apps/core/guide`),
    ),
    page("file.html", link(`${REPOSITORY}/blob/main/docs/gone.md`)),
    page("folder.html", link(`${REPOSITORY}/tree/main/crates/gone`)),
  ];

  const faults = findFaults(pages, headers(), (path) => tree.has(path));

  expect(byPage(faults)).toEqual([
    naming("file.html", "docs/gone.md"),
    naming("folder.html", "crates/gone"),
  ]);
});

test("Page with a broken link is not built, for the issues of the repository", () => {
  const pages = [
    page(
      "index.html",
      link(`${REPOSITORY}/security/advisories/new`),
      link(`${REPOSITORY}/blob/main/README.md`),
      link("https://github.com/vuejs/vitepress/issues"),
    ),
    page("issues.html", link(`${REPOSITORY}/issues`)),
    page("pull.html", link(`${REPOSITORY}/pull/1`)),
    page("pulls.html", link(`${REPOSITORY}/pulls`)),
    page("edit.html", link(`${REPOSITORY}/edit/main/README.md`)),
  ];

  const faults = findFaults(pages, headers(), () => true);

  expect(byPage(faults)).toEqual(
    byPage([
      naming("issues.html", "/issues"),
      naming("pull.html", "/pull/1"),
      naming("pulls.html", "/pulls"),
      naming("edit.html", "/edit/main/README.md"),
    ]),
  );
});

test("Page that the policy would break is not built, for an inline script that it does not know", () => {
  // The hash is of the script as it is written, with its last line break.
  const known = "document.documentElement.classList.add(`mac`);\n";
  const unknown = "window.unknown = true;";
  const pages = [
    page(
      "index.html",
      `<script id="check-mac-os">${known}</script>`,
      `<script type="module" src="/assets/app.js"></script>`,
    ),
    page("start.html", `<script>${known}</script>`, `<script>${unknown}</script>`),
  ];
  // The hash of the second is in the file, but not where a script is allowed.
  const policy = headers(hashOf(known), hashOf(unknown));

  const faults = findFaults(pages, policy, noFile);

  expect(faults).toEqual([
    { page: "start.html", found: expect.stringMatching(/script|sha256-/i) as unknown },
  ]);
});

test("Page that the policy would break is not built, for something of another host", () => {
  const drawn = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg'%3E%3C/svg%3E";
  const pages = [
    page(
      "index.html",
      `<link rel="canonical" href="https://guide.example/">`,
      `<link rel="stylesheet" href="/assets/style.css">`,
      `<img src="/logo.svg" srcset="/logo.svg 1x, /logo-large.svg 2x">`,
      `<img src="${drawn}">`,
      link("https://elsewhere.example/"),
    ),
    sheet(
      "assets/style.css",
      `@font-face{src:url(/assets/mono.woff2)}.icon{background:url("${drawn}")}`,
    ),
    page("script.html", `<script src="https://scripts.example/a.js"></script>`),
    page("style.html", `<link rel="stylesheet" href="https://styles.example/a.css">`),
    page("picture.html", `<img src="//pictures.example/a.png">`),
    page("pictures.html", `<img srcset="/a.png 1x, https://sets.example/a.png 2x">`),
    sheet("assets/font.css", `@font-face{src:url(https://fonts.example/a.woff2)}`),
    sheet("assets/image.css", `.icon{background:url("//images.example/a.png")}`),
    sheet("assets/import.css", `@import "https://imports.example/a.css";`),
  ];

  const faults = findFaults(pages, headers(), noFile);

  expect(byPage(faults)).toEqual(
    byPage([
      naming("script.html", "//scripts.example/a.js"),
      naming("style.html", "//styles.example/a.css"),
      naming("picture.html", "//pictures.example/a.png"),
      naming("pictures.html", "//sets.example/a.png"),
      naming("assets/font.css", "//fonts.example/a.woff2"),
      naming("assets/image.css", "//images.example/a.png"),
      naming("assets/import.css", "//imports.example/a.css"),
    ]),
  );
});

test("Page with a broken link is not built, for a link written in upper case", () => {
  const pages = [page("index.html", `<A HREF="/gone">to</A>`)];

  const faults = findFaults(pages, headers(), noFile);

  expect(faults).toEqual([naming("index.html", "/gone")]);
});

test("Page that the policy would break is not built, for an inline script written in upper case", () => {
  const unknown = "window.unknown = true;";
  const pages = [page("index.html", `<SCRIPT>${unknown}</SCRIPT >`)];

  const faults = findFaults(pages, headers(), noFile);

  expect(faults).toEqual([naming("index.html", hashOf(unknown))]);
});
