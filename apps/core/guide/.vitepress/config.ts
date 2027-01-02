// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { resolve } from "node:path";

import { defineConfig } from "vitepress";

import {
  hasFileIn,
  readBuiltPages,
  readHeadersFile,
} from "../../../../scripts/guide-pages/read-built-pages.ts";
import { findFaults } from "../page-check/find-faults.ts";

const repository = resolve(import.meta.dirname, "../../../..");

export default defineConfig({
  title: "Nolishido Core",
  lang: "en",
  srcDir: "pages",
  cleanUrls: true,
  // The components have light values only.
  appearance: false,
  themeConfig: {
    search: { provider: "local" },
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
