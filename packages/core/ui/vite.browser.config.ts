// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The tests that need a page, with its cascade, its layout and its focus. `vp test` alone does not
// take them: `test:page` runs them in a Chrome with no window, and by hand they run in a browser of
// the computer, without those that send real input.
import vue from "@vitejs/plugin-vue";
import { defineConfig } from "vite-plus";
import { preview } from "vite-plus/test/browser-preview";

import { realInput } from "./tests/real-input.ts";

/** Set by `test:page`, which opens the browser that takes real input. */
const takesRealInput = process.env["PAGE_TESTS_DEVTOOLS_PORT"] !== undefined;

export default defineConfig({
  plugins: [vue()],
  // Named so that they are prepared before the run: one that Vite finds in the middle of a run makes
  // it load the page again, and the run fails.
  optimizeDeps: { include: ["@tanstack/vue-table", "@tanstack/vue-virtual"] },
  test: {
    include: ["tests/**/*.browser.ts"],
    exclude: takesRealInput ? [] : ["tests/**/*.input.browser.ts"],
    browser: {
      enabled: true,
      provider: preview(),
      instances: [{ browser: "chromium", name: "page" }],
      // Vitest asks for one with no window in CI, which `preview` refuses. The browser is ours.
      headless: false,
      ui: false,
      screenshotFailures: false,
      commands: realInput,
    },
  },
});
