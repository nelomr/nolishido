// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { ShownValue } from "../atoms/shown-value.ts";

/** A column of a table: its name, what it holds and whether its order can be asked for. */
export interface TableColumn {
  readonly id: string;
  readonly label: string;
  readonly kind: "text" | "number";
  readonly canOrder?: boolean | undefined;
}

/** A cell as it is drawn: the value of one row in one column, if the row has it. */
export interface TableCell {
  readonly column: string;
  readonly kind: TableColumn["kind"];
  readonly value: ShownValue | undefined;
}

/** A row of a table, with its cells by the id of their column. */
export interface TableRow {
  readonly id: string;
  readonly cells: Readonly<Record<string, ShownValue>>;
}

/** Rows next to one another: the first one, counted from 0, and how many. */
export interface TableRange {
  readonly first: number;
  readonly count: number;
}

/** How many rows there are in all, as far as it is known. */
export type TableTotal =
  | { readonly kind: "known" | "at-least"; readonly count: number }
  | { readonly kind: "unknown" };

/** The words of the app that a table says. */
export interface TableTexts {
  readonly empty: string;
  readonly waiting: string;
}

/**
 * The cells of a row in the order of the columns. The ids come from data, so a cell is taken only when
 * the row has it as its own: a column named `__proto__` or `constructor` is one more column.
 */
export function cellsOf(row: TableRow, columns: readonly TableColumn[]): TableCell[] {
  return columns.map(({ id, kind }) => ({
    column: id,
    kind,
    value: Object.hasOwn(row.cells, id) ? row.cells[id] : undefined,
  }));
}
