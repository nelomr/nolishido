// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { ShownValue } from "../atoms/shown-value.ts";

/** A value beside its name. */
export interface ShownField {
  readonly id: string;
  readonly label: string;
  readonly value: ShownValue;
}
