// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { PiniaColada, PiniaColadaQueryHooksPlugin } from "@pinia/colada";
import { createPinia } from "pinia";
import { createApp } from "vue";
import type { App } from "vue";

import { createTauriErrorReportPort } from "../error-report/adapters/tauri-error-report-port.ts";
import {
  errorReporter,
  reportFailedLoad,
  watchUnexpectedErrors,
} from "../error-report/error-sources.ts";
import { createTauriAppInfoPort } from "../features/about/adapters/tauri-app-info-port.ts";
import { APP_INFO_PORT_KEY } from "../features/about/composables/app-info-port-key.ts";
import AppRoot from "./app-root.vue";

/** Starts the app in `root`. The errors are watched first, so that a page without it is reported. */
export function mountApp(root: HTMLElement | null): App {
  const app = createApp(AppRoot);
  const report = errorReporter(createTauriErrorReportPort());
  watchUnexpectedErrors(app, window, report);
  if (root === null) {
    throw new Error("The page has no #app element");
  }
  app.use(createPinia());
  app.use(PiniaColada, {
    plugins: [PiniaColadaQueryHooksPlugin({ onError: reportFailedLoad(report) })],
  });
  app.provide(APP_INFO_PORT_KEY, createTauriAppInfoPort());
  app.mount(root);
  return app;
}
