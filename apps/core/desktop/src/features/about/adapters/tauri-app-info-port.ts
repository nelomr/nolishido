// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { invoke } from "@tauri-apps/api/core";

import type { AppInfo, AppInfoPort } from "../ports/app-info-port.ts";

function hasString(value: object, key: string): boolean {
  return key in value && typeof Reflect.get(value, key) === "string";
}

function isAppInfo(value: unknown): value is AppInfo {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  return (
    hasString(value, "version") && hasString(value, "identifier") && hasString(value, "productName")
  );
}

async function readAppInfo(): Promise<AppInfo> {
  const result: unknown = await invoke("app_info");
  if (!isAppInfo(result)) {
    throw new Error("app_info returned an unexpected payload");
  }
  return result;
}

export function createTauriAppInfoPort(): AppInfoPort {
  return { read: readAppInfo };
}
