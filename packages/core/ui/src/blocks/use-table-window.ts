// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { defaultRangeExtractor, type Range, useVirtualizer } from "@tanstack/vue-virtual";
import { computed, nextTick, onBeforeUnmount, onMounted, type Ref, shallowRef, watch } from "vue";

import { rangeToAsk, type RowsWanted } from "./needed-range.ts";
import type { TableRange } from "./table-columns.ts";
import type { TableOrder } from "./table-order.ts";
import { type RowSpaces, spacesAround } from "./table-window.ts";

/** A row of one line, until it is measured. */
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
}

/** The rows of a long table that are in sight, as its region is scrolled. */
export function useTableWindow(parts: TableWindowParts): TableWindow {
  const headHeight = useHeightOf(parts.head);
  const virtualizer = useVirtualizer<HTMLElement, Element>(
    computed(() => ({
      enabled: parts.long(),
      count: parts.count(),
      getScrollElement: parts.region,
      estimateSize: () => ROW_HEIGHT,
      overscan: OVERSCAN,
      rangeExtractor: drawnRange,
      scrollMargin: headHeight.value,
    })),
  );
  const items = computed(() => virtualizer.value.getVirtualItems());

  return {
    places: computed(() => items.value.map(({ index }) => index)),
    spaces: computed(() =>
      spacesAround(items.value, virtualizer.value.getTotalSize(), headHeight.value),
    ),
    measure: (part) => {
      const element = elementOf(part);
      // Once the rows and their room are all in place: a height read while they are drawn lays out
      // a table that is shorter for that moment.
      void nextTick(() => virtualizer.value.measureElement(element));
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
  };
}

const keyOf = ({ first, count }: TableRange): string => `${first} ${count}`;

/** The ranges asked for while the rows in sight are the same ones. */
const useAskedInSight = () => {
  const ranges = new Set<string>();
  let sight = "";
  return {
    look: (inSight: TableRange): void => {
      if (keyOf(inSight) !== sight) {
        sight = keyOf(inSight);
        ranges.clear();
      }
    },
    has: (range: TableRange): boolean => ranges.has(keyOf(range)),
    add: (range: TableRange): void => void ranges.add(keyOf(range)),
    forget: (): void => ranges.clear(),
  };
};

export interface RowRequests {
  readonly window: TableWindow;
  readonly region: () => HTMLElement | null;
  readonly order: () => TableOrder | undefined;
  /** What the table knows of its rows, when it is long. */
  readonly rows: () => Pick<RowsWanted, "here" | "total"> | undefined;
  readonly ask: (range: TableRange) => void;
}

/** Asks for the rows that come into sight and are not here, and begins again with another order. */
export function useRowRequests({ window, region, order, rows, ask }: RowRequests): void {
  let asked: TableRange | undefined;
  // An app that keeps only the page that it was asked for would be asked for two pages in turn, with
  // no end, when both are in sight.
  const askedInSight = useAskedInSight();

  watch([() => order()?.column, () => order()?.direction], () => {
    // The same page of another order is other rows.
    asked = undefined;
    askedInSight.forget();
    const element = region();
    if (element !== null) {
      element.scrollTop = 0;
    }
  });

  const wanted = (): TableRange | undefined => {
    const known = rows();
    const inSight = window.inSight();
    const atRest = window.atRest();
    if (inSight === undefined) {
      return undefined;
    }
    askedInSight.look(inSight);
    return known ? rangeToAsk({ ...known, inSight, atRest, asked }) : undefined;
  };
  watch(
    wanted,
    (range) => {
      if (range !== undefined && !askedInSight.has(range)) {
        askedInSight.add(range);
        asked = range;
        ask(range);
      }
    },
    { flush: "post", immediate: true },
  );
}
