// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { invoke } from "@tauri-apps/api/core";

import type { AppInfo, AppInfoPort } from "../ports/app-info-port.ts";

// The shape is that of our own command, held by a test of it in Rust.
function readAppInfo(): Promise<AppInfo> {
  return invoke<AppInfo>("app_info");
}

export function createTauriAppInfoPort(): AppInfoPort {
  return { read: readAppInfo };
}
