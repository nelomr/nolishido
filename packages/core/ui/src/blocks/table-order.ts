// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { IconName } from "../atoms/icon-shapes.ts";

/** The order of the rows of a table: by which column, and which way. */
export interface TableOrder {
  readonly column: string;
  readonly direction: "ascending" | "descending";
}

/** The order to ask for when the name of a column is pressed, from the order that the rows have. */
export function nextOrder(current: TableOrder | undefined, column: string): TableOrder {
  const again = current?.column === column && current.direction === "ascending";
  return { column, direction: again ? "descending" : "ascending" };
}

/** Which way the rows go by a column, if they are ordered by it. */
export function directionOf(
  order: TableOrder | undefined,
  column: string,
): TableOrder["direction"] | undefined {
  return order?.column === column ? order.direction : undefined;
}

/** The sign beside the name of a column whose order can be asked for. */
export function orderSign(direction: TableOrder["direction"] | undefined): IconName {
  if (direction === undefined) {
    return "chevrons-up-down";
  }
  return direction === "ascending" ? "chevron-up" : "chevron-down";
}
