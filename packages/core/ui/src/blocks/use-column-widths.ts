// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { onBeforeUnmount, onMounted, type Ref, watch } from "vue";

/** The table takes back the widths of its columns from what it holds. */
const release = (table: HTMLTableElement): void => {
  table.style.removeProperty("table-layout");
  for (const column of table.querySelectorAll("col")) {
    column.style.removeProperty("width");
  }
};

/** Keeps each column as wide as it is with the rows that are drawn now. */
const fix = (table: HTMLTableElement): void => {
  release(table);
  const heads = [...table.querySelectorAll("thead th")];
  const widths = heads.map((head) => head.getBoundingClientRect().width);
  table.querySelectorAll("col").forEach((column, index) => {
    column.style.setProperty("width", `${widths.at(index) ?? 0}px`);
  });
  table.style.setProperty("table-layout", "fixed");
};

export interface ColumnWidths {
  /** What scrolls: another width of it gives other widths to the columns. */
  readonly region: Readonly<Ref<HTMLElement | null>>;
  readonly table: Readonly<Ref<HTMLTableElement | null>>;
  /** What tells one set of columns from another. */
  readonly columns: () => string;
  /** Whether the widths are to be kept and a row that is here is drawn. */
  readonly ready: () => boolean;
}

/**
 * Reads the widths of the columns once, from the first rows that are drawn, so that rows that come
 * later do not move them; and again only for other columns or another width of the place.
 */
export function useColumnWidths({ region, table, columns, ready }: ColumnWidths): void {
  let read: string | undefined;
  let observer: ResizeObserver | undefined;

  const readWidths = (): void => {
    const width = region.value?.clientWidth ?? 0;
    const now = `${width} ${columns()}`;
    if (table.value === null || width === 0 || !ready() || now === read) {
      return;
    }
    fix(table.value);
    read = now;
  };
  const request = (): void => {
    // Laid out first, so that the fonts that the rows need are asked for before they are waited for.
    region.value?.getBoundingClientRect();
    void document.fonts.ready.then(readWidths);
  };

  watch(
    columns,
    () => {
      if (table.value !== null) {
        release(table.value);
      }
      read = undefined;
      request();
    },
    { flush: "post" },
  );
  watch(ready, request, { flush: "post" });
  onMounted(() => {
    observer = new ResizeObserver(request);
    if (region.value !== null) {
      observer.observe(region.value);
    }
  });
  onBeforeUnmount(() => observer?.disconnect());
}
