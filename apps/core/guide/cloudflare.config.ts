// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "nolishido-guide",
    compatibilityDate: "2026-12-16",
    // Static files only: no code runs. `/app` is served from `app.html`, with no redirect.
    assets: { htmlHandling: "auto-trailing-slash", notFoundHandling: "404-page" },
    // No `domains`: the address is already tied to the Worker, and naming it here would make each deploy ask to
    // change it, which needs a wider token. A deploy takes no domain away.
    workersDev: false,
    previewUrls: false,
  },
});
