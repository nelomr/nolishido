// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { InjectionKey } from "vue";

import type { AppInfoPort } from "../ports/app-info-port.ts";

export const APP_INFO_PORT_KEY: InjectionKey<AppInfoPort> = Symbol("app-info-port");
