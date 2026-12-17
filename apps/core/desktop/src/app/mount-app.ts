// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { PiniaColada } from "@pinia/colada";
import { createPinia } from "pinia";
import { createApp } from "vue";
import type { App } from "vue";

import { createTauriAppInfoPort } from "../features/about/adapters/tauri-app-info-port.ts";
import { APP_INFO_PORT_KEY } from "../features/about/composables/app-info-port-key.ts";
import AppRoot from "./app-root.vue";

export function mountApp(root: HTMLElement): App {
  const app = createApp(AppRoot);
  app.use(createPinia());
  app.use(PiniaColada);
  app.provide(APP_INFO_PORT_KEY, createTauriAppInfoPort());
  app.mount(root);
  return app;
}
