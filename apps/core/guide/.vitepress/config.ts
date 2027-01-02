// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { defineConfig, postcssIsolateStyles } from "vitepress";

import {
  hasFileIn,
  readBuiltPages,
  readHeadersFile,
} from "../../../../scripts/guide-pages/read-built-pages.ts";
import { thirdPartyLicences } from "../../../../scripts/guide-pages/third-party-licences.ts";
import { findFaults } from "../page-check/find-faults.ts";
import { codeTheme } from "./code-theme.ts";
import { releaseVersion } from "./release-version.ts";
import { searchWithoutStorage } from "./search-without-storage.ts";

const repository = resolve(import.meta.dirname, "../../../..");
/** The one of the root, which each release raises. */
const version = releaseVersion(readFileSync(resolve(repository, "package.json"), "utf8"));

export default defineConfig({
  title: "Nolishido Core",
  titleTemplate: ":title, Nolishido Core",
  // The page of an address that is not found has no source of its own to take a title from.
  transformHtml: (code, id) =>
    id.endsWith("404.html") ? code.replace("<title>404, ", "<title>Page not found, ") : undefined,
  description: "Developer guide of the Nolishido core.",
  head: [["link", { rel: "icon", type: "image/svg+xml", href: "/favicon.svg" }]],
  markdown: { theme: codeTheme },
  lang: "en",
  srcDir: "pages",
  cleanUrls: true,
  // The components have light values only.
  appearance: false,
  themeConfig: {
    // The name is written beside the mark, which says nothing by itself.
    logo: { src: "/mark.svg", alt: "" },
    // The tooltip of the link is this without its tags, so a space stays between the two.
    siteTitle: `Nolishido Core <span class="guide-version">Version ${version}</span>`,
    search: { provider: "local", options: { detailedView: false, disableQueryPersistence: true } },
    sidebar: [
      { text: "What it is", link: "/" },
      { text: "Get started", link: "/start" },
      { text: "Build an app", link: "/app" },
      { text: "Use the components", link: "/components" },
      { text: "Security", link: "/security" },
    ],
    docFooter: { prev: "Previous", next: "Next" },
    footer: {
      message:
        '<a href="/licences">Licences</a> <a href="https://github.com/nelomr/nolishido">Source</a> <a href="https://github.com/nelomr/nolishido/blob/main/SECURITY.md">Security policy</a> <a href="https://nolishido.com/legal/privacy">Privacy policy</a> <a href="https://nolishido.com/legal/notice">Legal notice</a>',
    },
    notFound: {
      code: "",
      title: "Page not found",
      quote: "The address may have a mistake, or the page may have moved.",
      linkText: "Go to the first page",
      linkLabel: "Go to the first page",
    },
  },
  // The rules of the theme and of the guide stay out of the box of an example, which would lose its own without this.
  vite: {
    plugins: [searchWithoutStorage(), thirdPartyLicences(resolve(repository, "packages/core/ui"))],
    css: {
      postcss: {
        plugins: [
          postcssIsolateStyles({
            // The package has a `base.css` too, which its examples need.
            includeFiles: [
              /theme-default[/\\]styles[/\\](?:base|components[/\\]vp-doc)\.css/,
              /\.vitepress[/\\]theme[/\\]guide\.css/,
            ],
          }),
        ],
      },
    },
  },
  // The built folder and its headers are whole here. A failed build leaves them behind.
  buildEnd: async ({ outDir }) => {
    const [pages, policy] = await Promise.all([readBuiltPages(outDir), readHeadersFile(outDir)]);
    const faults = findFaults(pages, policy, hasFileIn(repository));
    if (faults.length > 0) {
      throw new Error(faults.map((fault) => `${fault.page}: ${fault.found}`).join("\n"));
    }
  },
});
