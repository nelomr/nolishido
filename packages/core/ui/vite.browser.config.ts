// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The tests that need a page, with its cascade, its layout and its focus. They are run by hand, in a
// browser of the computer: `vp test` alone does not take them.
import vue from "@vitejs/plugin-vue";
import { defineConfig } from "vite-plus";
import { preview } from "vite-plus/test/browser-preview";

export default defineConfig({
  plugins: [vue()],
  test: {
    include: ["tests/**/*.browser.ts"],
    browser: {
      enabled: true,
      provider: preview(),
      instances: [{ browser: "chromium", name: "page" }],
      ui: false,
      screenshotFailures: false,
    },
  },
});
