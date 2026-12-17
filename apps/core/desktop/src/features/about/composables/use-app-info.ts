// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { useQuery } from "@pinia/colada";
import type { UseQueryReturn } from "@pinia/colada";
import { inject } from "vue";

import type { AppInfo } from "../ports/app-info-port.ts";
import { APP_INFO_PORT_KEY } from "./app-info-port-key.ts";

export function useAppInfo(): UseQueryReturn<AppInfo> {
  const port = inject(APP_INFO_PORT_KEY);
  if (port === undefined) {
    throw new Error("AppInfoPort is not provided");
  }
  return useQuery({ key: ["app-info"], query: () => port.read() });
}
