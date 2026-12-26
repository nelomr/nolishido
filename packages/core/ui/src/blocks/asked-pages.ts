// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { isWholePageHere, pagesOf, type RowsWanted } from "./needed-range.ts";
import type { TableRange } from "./table-columns.ts";

/**
 * The memory of the pages that a long table asked for. A page is not asked again until it has come,
 * and one that came and went away not while the rows in sight are the same: an app that keeps only
 * the page that it was asked for would otherwise be asked for two pages in turn, with no end.
 */
export interface AskedPages {
  /** Takes note of the rows that have come and of those in sight, when they are known. */
  readonly look: (
    rows: Pick<RowsWanted, "here" | "total">,
    inSight: TableRange | undefined,
  ) => void;
  /** The first places of the pages that are not to be asked for now. */
  readonly pages: () => ReadonlySet<number>;
  readonly add: (range: TableRange) => void;
  readonly forget: () => void;
}

export function askedPages(): AskedPages {
  /** Asked and not come. */
  const owed = new Set<number>();
  /** Come while the rows in sight are the same. */
  const come = new Set<number>();
  let sight = "";
  return {
    look: ({ here, total }, inSight) => {
      const now = inSight ? `${inSight.first} ${inSight.count}` : sight;
      if (now !== sight) {
        sight = now;
        come.clear();
      }
      for (const page of owed) {
        if (isWholePageHere(page, here, total)) {
          owed.delete(page);
          come.add(page);
        }
      }
    },
    pages: () => new Set([...owed, ...come]),
    add: (range) => pagesOf(range).forEach((page) => owed.add(page)),
    forget: () => {
      owed.clear();
      come.clear();
    },
  };
}
