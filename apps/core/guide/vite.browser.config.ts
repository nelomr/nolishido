// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The tests of the built guide in a page. `vp test` alone does not take them: `test:page` runs them
// in a Chrome with no window. They read the built folder and do not build it.
import { defineConfig } from "vite-plus";
import { preview } from "vite-plus/test/browser-preview";

import { realInput } from "../../../scripts/page-tests/real-input.ts";
import { serveBuilt } from "./tests/serve-built.ts";

export default defineConfig({
  plugins: [serveBuilt()],
  test: {
    include: ["tests/**/*.browser.ts"],
    browser: {
      enabled: true,
      provider: preview(),
      commands: realInput,
      instances: [{ browser: "chromium", name: "page" }],
      // Vitest asks for one with no window in CI, which `preview` refuses. The browser is ours.
      headless: false,
      ui: false,
      screenshotFailures: false,
    },
  },
});
