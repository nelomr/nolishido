// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { useQuery } from "@pinia/colada";
import type { UseQueryReturn } from "@pinia/colada";
import { inject } from "vue";

import type { AppInfo } from "../ports/app-info-port.ts";
import { APP_INFO_PORT_KEY } from "./app-info-port-key.ts";

type AppInfoLoad = Pick<UseQueryReturn<AppInfo>, "state" | "isLoading"> & {
  /** Asks again; while a try runs, the shell is not asked a second time. */
  readonly retry: () => void;
};

export function useAppInfo(): AppInfoLoad {
  const port = inject(APP_INFO_PORT_KEY);
  if (port === undefined) {
    throw new Error("AppInfoPort is not provided");
  }
  // The identity of a running app does not change. A load that failed is still asked again.
  const { state, isLoading, refresh } = useQuery({
    key: ["app-info"],
    query: () => port.read(),
    staleTime: Number.POSITIVE_INFINITY,
  });
  const retry = (): void => {
    void refresh();
  };
  return { state, isLoading, retry };
}
