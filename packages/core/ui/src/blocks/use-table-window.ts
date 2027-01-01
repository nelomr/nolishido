// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { defaultRangeExtractor, type Range, useVirtualizer } from "@tanstack/vue-virtual";
import { computed, nextTick, onBeforeUnmount, onMounted, type Ref, shallowRef, watch } from "vue";

import { askedPages } from "./asked-pages.ts";
import { rangesToAsk, type RowsWanted } from "./needed-range.ts";
import type { TableRange } from "./table-columns.ts";
import type { TableOrder } from "./table-order.ts";
import { type RowSpaces, spacesAround } from "./table-window.ts";

/** What a row of one line is taken to be, until one is measured. */
const ROW_HEIGHT = 37;
/** The rows drawn out of sight on each side, so that a step of the scroll finds them there. */
const OVERSCAN = 8;
/** The most rows in the page, however high the region is. */
const MOST_ROWS = 100;

const drawnRange = (range: Range): number[] => defaultRangeExtractor(range).slice(0, MOST_ROWS);

/** The height of an element, measured when it is drawn and each time that it changes. */
const useHeightOf = (element: () => HTMLElement | null): Readonly<Ref<number>> => {
  const height = shallowRef(0);
  let observer: ResizeObserver | undefined;

  onMounted(() => {
    observer = new ResizeObserver(() => (height.value = element()?.offsetHeight ?? 0));
    const observed = element();
    if (observed !== null) {
      observer.observe(observed);
    }
  });
  onBeforeUnmount(() => observer?.disconnect());

  return height;
};

/** The element of what a template ref gives: an element, or the root of a component. */
const elementOf = (part: unknown): Element | null => {
  const node = typeof part === "object" && part !== null && "$el" in part ? part.$el : part;
  return node instanceof Element ? node : null;
};

/** The lowest of the rows that are drawn beside a row, itself among them: that of one line. */
const lowestAround = (row: Element | null): number => {
  const rows = row?.parentElement?.querySelectorAll<HTMLElement>(":scope > [data-index]") ?? [];
  const heights = Array.from(rows, (drawn) => drawn.offsetHeight).filter((height) => height > 0);
  return heights.length > 0 ? Math.min(...heights) : 0;
};

export interface TableWindowParts {
  /** What scrolls, once it is drawn. */
  readonly region: () => HTMLElement | null;
  /** The head of the table, which the rows scroll under. */
  readonly head: () => HTMLElement | null;
  /** Whether the table draws only what is in sight. */
  readonly long: () => boolean;
  /** How many rows the scroll covers. */
  readonly count: () => number;
}

export interface TableWindow {
  /** The places of the rows to draw, counted from 0. */
  readonly places: Readonly<Ref<readonly number[]>>;
  readonly spaces: Readonly<Ref<RowSpaces>>;
  /** Takes each row that is drawn, so that its height is measured. */
  readonly measure: (part: unknown) => void;
  /** The rows in sight, when the region has been laid out where it is now. */
  readonly inSight: () => TableRange | undefined;
  readonly atRest: () => boolean;
  /** Takes the region back to its first row. */
  readonly toStart: () => void;
}

/** The rows of a long table that are in sight, as its region is scrolled. */
export function useTableWindow(parts: TableWindowParts): TableWindow {
  const headHeight = useHeightOf(parts.head);
  // Of the first rows that are drawn, and kept: an engine, a font or a size of text can make a line of
  // any height, and a row that is not as high as it was taken to be moves the scroll when it is measured.
  let oneLine = 0;
  const virtualizer = useVirtualizer<HTMLElement, Element>(
    computed(() => ({
      enabled: parts.long(),
      count: parts.count(),
      getScrollElement: parts.region,
      estimateSize: () => oneLine || ROW_HEIGHT,
      overscan: OVERSCAN,
      rangeExtractor: drawnRange,
      scrollMargin: headHeight.value,
    })),
  );
  const items = computed(() => virtualizer.value.getVirtualItems());

  const learnOneLine = (row: Element | null): void => {
    if (oneLine !== 0) {
      return;
    }
    oneLine = lowestAround(row);
    if (oneLine !== 0 && oneLine !== ROW_HEIGHT) {
      // Once: the room of the rows that were never drawn is counted again with what was learnt.
      virtualizer.value.measure({ keepMeasured: true });
    }
  };

  return {
    places: computed(() => items.value.map(({ index }) => index)),
    spaces: computed(() =>
      spacesAround(items.value, virtualizer.value.getTotalSize(), headHeight.value),
    ),
    measure: (part) => {
      const element = elementOf(part);
      // Once the rows and their room are all in place: a height read while they are drawn lays out
      // a table that is shorter for that moment.
      void nextTick(() => {
        learnOneLine(element);
        virtualizer.value.measureElement(element);
      });
    },
    inSight: () => {
      const { range, scrollOffset } = virtualizer.value;
      const at = parts.region()?.scrollTop ?? 0;
      // Between a move of the region and its event, what the library has in sight is of before.
      if (range === null || Math.abs(at - (scrollOffset ?? 0)) >= 1) {
        return undefined;
      }
      return { first: range.startIndex, count: range.endIndex - range.startIndex + 1 };
    },
    atRest: () => !virtualizer.value.isScrolling,
    // Asked of the library: it learns of a move of the region only from its event, and until then a row
    // that changes its height would take the region back to where it was.
    toStart: () => virtualizer.value.scrollToOffset(0),
  };
}

export interface RowRequests {
  readonly window: TableWindow;
  readonly order: () => TableOrder | undefined;
  /** What the table knows of its rows, when it is long. */
  readonly rows: () => Pick<RowsWanted, "here" | "total"> | undefined;
  readonly ask: (range: TableRange) => void;
}

/** Asks for the rows that come into sight and are not here, and begins again with another order. */
export function useRowRequests({ window, order, rows, ask }: RowRequests): void {
  const asked = askedPages();
  const column = (): string | undefined => order()?.column;
  const direction = (): string | undefined => order()?.direction;

  watch([column, direction], () => {
    // The same page of another order is other rows.
    asked.forget();
    window.toStart();
  });

  const due = (): readonly TableRange[] => {
    const known = rows();
    const inSight = window.inSight();
    const atRest = window.atRest();
    if (known === undefined) {
      return [];
    }
    asked.look(known, inSight);
    return inSight ? rangesToAsk({ ...known, inSight, atRest, askedPages: asked.pages() }) : [];
  };
  // The order too: with another one, rows are due though the rows and the sight are the same.
  watch(
    [due, column, direction],
    ([ranges]) => {
      for (const range of ranges) {
        asked.add(range);
        ask(range);
      }
    },
    { flush: "post", immediate: true },
  );
}
