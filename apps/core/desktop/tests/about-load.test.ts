// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The load of the About screen: the panel drawn in a state, and the data that its container binds,
// read from a shell that counts how many times it is asked.

import type { LoadState } from "@nolishido/ui";
import { PiniaColada } from "@pinia/colada";
import { createPinia } from "pinia";
import { expect, test, vi } from "vite-plus/test";
import { createSSRApp } from "vue";

import { inComponent } from "../../../../packages/core/ui/tests/component-scope.ts";
import {
  elementsByTag,
  elementsIn,
  readMarkup,
  rendered,
  textOf,
  textsOfRole,
} from "../../../../packages/core/ui/tests/rendered-markup.ts";
import { SHELL_TEXTS } from "../src/app/shell-texts.ts";
import AboutPanel from "../src/features/about/components/about-panel.vue";
import { APP_INFO_PORT_KEY } from "../src/features/about/composables/app-info-port-key.ts";
import { useAppInfo } from "../src/features/about/composables/use-app-info.ts";
import type { AppInfo, AppInfoPort } from "../src/features/about/ports/app-info-port.ts";

const REPORTED: AppInfo = {
  productName: "Nolishido Core",
  version: "0.5.0",
  identifier: "com.nolishido.shell",
};

const REFUSAL = new Error("the shell does not answer");

const drawnScreen = async (state: LoadState<AppInfo>, loading: boolean) => {
  const props = { state, loading, texts: SHELL_TEXTS.about, loadTexts: SHELL_TEXTS.load };
  const screen = readMarkup(await rendered(AboutPanel, props));
  return {
    titles: elementsByTag(screen, "h1").map(textOf),
    values: elementsIn(screen)
      .filter(({ tag }) => tag === "h2" || tag === "dd")
      .map(textOf),
    status: textsOfRole(screen, "status"),
    alert: textsOfRole(screen, "alert"),
    buttons: elementsByTag(screen, "button").map(textOf),
  };
};

const settled = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

/** What the container of the screen gets, once the first answer of the shell is in. */
const loadedOnce = async (read: AppInfoPort["read"]) => {
  const app = createSSRApp({});
  app.use(createPinia());
  app.use(PiniaColada);
  app.provide(APP_INFO_PORT_KEY, { read });
  const { made } = app.runWithContext(() => inComponent(useAppInfo));
  await settled();
  return made;
};

test("Screen that is loading", async () => {
  expect(await drawnScreen({ status: "pending" }, true)).toEqual({
    titles: ["About"],
    values: [],
    status: [""],
    alert: [""],
    buttons: [],
  });
});

test("Load that is tried again and works", async () => {
  const read = vi.fn<AppInfoPort["read"]>().mockRejectedValueOnce(REFUSAL);
  read.mockResolvedValue(REPORTED);
  const { state, isLoading, retry } = await loadedOnce(read);
  const failed = await drawnScreen(state.value, isLoading.value);

  retry();
  await settled();
  const retried = await drawnScreen(state.value, isLoading.value);

  expect({ asked: read.mock.calls.length, failed, retried }).toEqual({
    asked: 2,
    failed: {
      titles: ["About"],
      values: [],
      status: [""],
      alert: ["The version could not be read."],
      buttons: ["Try again"],
    },
    retried: {
      titles: ["About"],
      values: ["Nolishido Core", "0.5.0"],
      status: [],
      alert: [],
      buttons: [],
    },
  });
});

test("Trying again while a try runs", async () => {
  const read = vi.fn<AppInfoPort["read"]>().mockRejectedValueOnce(REFUSAL);
  read.mockReturnValue(Promise.withResolvers<AppInfo>().promise);
  const { state, isLoading, retry } = await loadedOnce(read);
  read.mockClear();

  retry();
  await settled();
  const running = isLoading.value;
  const screen = await drawnScreen(state.value, isLoading.value);
  retry();
  await settled();

  expect({ running, screen, asked: read.mock.calls.length }).toEqual({
    running: true,
    screen: { titles: ["About"], values: [], status: [""], alert: [""], buttons: ["Try again"] },
    asked: 1,
  });
});
