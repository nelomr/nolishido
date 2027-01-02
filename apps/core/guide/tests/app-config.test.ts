// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The configuration that the guide gives to a reader, held to that of the app that CI builds.
import { readFile } from "node:fs/promises";

import { expect, test } from "vite-plus/test";

interface AppConfig {
  readonly app: { readonly windows: readonly object[] };
}

const isAppConfig = (value: unknown): value is AppConfig =>
  typeof value === "object" &&
  value !== null &&
  "app" in value &&
  typeof value.app === "object" &&
  value.app !== null &&
  "windows" in value.app &&
  Array.isArray(value.app.windows);

const configAt = async (path: string): Promise<AppConfig> => {
  const value: unknown = JSON.parse(await readFile(new URL(path, import.meta.url), "utf8"));
  if (!isAppConfig(value)) {
    throw new Error(`${path} is not the configuration of an app`);
  }
  return value;
};

test("Configuration of the guide is that of the app but for its names", async () => {
  const built = await configAt("../../desktop/src-tauri/tauri.conf.json");

  const shown = await configAt("../examples/app/tauri.conf.json");

  expect(shown).toEqual({
    ...built,
    productName: "My App",
    identifier: "com.example.my-app",
    app: {
      ...built.app,
      windows: built.app.windows.map((window) => ({ ...window, title: "My App" })),
    },
  });
});
