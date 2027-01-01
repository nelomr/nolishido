// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// What the production build of an app takes of the package.
import { fileURLToPath } from "node:url";

import vue from "@vitejs/plugin-vue";
import { build, type Plugin } from "vite-plus";
import { expect, test } from "vite-plus/test";

const PACKAGE = fileURLToPath(new URL("../", import.meta.url));
/** A file of an app that depends on the package, from where it finds it by its name. */
const APP = fileURLToPath(new URL("../../../../apps/core/desktop/index.html", import.meta.url));
const ENTRY = "virtual:app";

/** An app of one script, which is not written anywhere. */
const appOf = (component: string): Plugin => ({
  name: "app-of-one-script",
  resolveId(id, importer) {
    if (id === ENTRY) {
      return `\0${ENTRY}`;
    }
    return importer === `\0${ENTRY}` ? this.resolve(id, APP, { skipSelf: true }) : null;
  },
  load: (id) =>
    id === `\0${ENTRY}`
      ? `import { ${component} } from "@nolishido/ui";
         import { createApp } from "vue";
         createApp(${component}).mount("#page");`
      : null,
});

/** The modules that leave code in the build of an app that imports one component. */
const modulesOf = async (component: string): Promise<string[]> => {
  const built = await build({
    configFile: false,
    root: PACKAGE,
    logLevel: "silent",
    plugins: [vue(), appOf(component)],
    build: { write: false, rollupOptions: { input: ENTRY } },
  });
  return [built]
    .flat()
    .flatMap((result) => ("output" in result ? result.output : []))
    .flatMap((file) => (file.type === "chunk" ? Object.entries(file.modules) : []))
    .filter(([, module]) => module.renderedLength > 0)
    .map(([id]) => id.replaceAll("\\", "/"));
};

/** The packages of TanStack among them. */
const tablePackages = (modules: readonly string[]): string[] =>
  [
    ...new Set(
      modules.flatMap((id) => /node_modules\/@tanstack\/([^/]+)\//.exec(id)?.slice(1) ?? []),
    ),
  ].toSorted();

/** Built once, outside the test, so that its time limit is not spent on it. */
const WITH_A_BUTTON = await modulesOf("AppButton");
const WITH_A_TABLE = await modulesOf("TableBlock");

/** What a table is built on, which an app that draws one has. */
const BUILT_ON = ["table-core", "virtual-core", "vue-table", "vue-virtual"];

test("App that draws no table", () => {
  const inTheTableApp = tablePackages(WITH_A_TABLE);

  expect({
    button: {
      drawn: WITH_A_BUTTON.some((id) => id.includes("/atoms/app-button.vue")),
      ofTheTable: tablePackages(WITH_A_BUTTON),
    },
    table: BUILT_ON.filter((name) => inTheTableApp.includes(name)),
  }).toEqual({
    button: { drawn: true, ofTheTable: [] },
    table: BUILT_ON,
  });
});
