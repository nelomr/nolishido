// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// A long table, as a browser lays it out and scrolls it. The clock of the page is in the hands of the
// test, so a scroll rests only when a test says so.
import { expect, test, vi } from "vite-plus/test";
import { page } from "vite-plus/test/browser";
import { h, nextTick, shallowRef } from "vue";

import {
  TableBlock,
  type TableColumn,
  type TableOrder,
  type TableRange,
  type TableRow,
  type TableTotal,
} from "../src/index.ts";
import { every, inPage, isInside, linesOf, usePage, wordsOf } from "./in-page.ts";

usePage();

const WAITING = "Not here yet";

const COLUMNS: readonly TableColumn[] = [
  { id: "title", label: "Title", kind: "text", canOrder: true },
  { id: "author", label: "Author", kind: "text" },
];

/** The words of the two cells of the row at a place, counted from 0. */
type Words = (place: number) => readonly [title: string, author: string];

const plain: Words = (place) => [`Book ${place + 1}`, "M. Costa"];

const rowsFrom = (first: number, count: number, words: Words): TableRow[] =>
  Array.from({ length: count }, (_row, index) => {
    const [title, author] = words(first + index);
    return {
      id: title,
      cells: { title: { text: title, form: "text" }, author: { text: author, form: "text" } },
    };
  });

/** Until the browser has scrolled and laid out, and what follows from that has been drawn. */
const painted = (): Promise<number> =>
  new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done)));

/** The scroll stops: the time that a table waits for that goes by. */
const rest = async (): Promise<void> => {
  await painted();
  await vi.advanceTimersByTimeAsync(1000);
  await painted();
};

/** The rows of the body that are read: a row of space is hidden from who reads. */
const dataRows = (host: HTMLElement): HTMLElement[] =>
  every('tbody tr:not([aria-hidden="true"])', host);

/** The place of a row among all, counted from 0; `aria-rowindex` counts from 1, and the head. */
const placeOf = (row: Element): number =>
  Number(row.getAttribute("aria-rowindex") ?? Number.NaN) - 2;

/** What scrolls up and down inside the table; with nothing that does, the box around it. */
const regionOf = (host: HTMLElement): HTMLElement =>
  every("*", host).find(
    (element) =>
      element.scrollHeight > element.clientHeight + 1 &&
      ["auto", "scroll"].includes(getComputedStyle(element).overflowY),
  ) ?? host;

/** The rows that are in sight, under the names of the columns. */
const seenRows = (host: HTMLElement): HTMLElement[] => {
  const top = host.querySelector("thead")?.getBoundingClientRect().bottom ?? 0;
  const { bottom } = regionOf(host).getBoundingClientRect();
  return dataRows(host).filter((row) => {
    const box = row.getBoundingClientRect();
    return box.bottom > top + 1 && box.top < bottom - 1;
  });
};

const rowAt = (host: HTMLElement, place: number): HTMLElement | undefined =>
  dataRows(host).find((row) => placeOf(row) === place);

const isSeen = (host: HTMLElement, place: number): boolean =>
  seenRows(host).some((row) => placeOf(row) === place);

/** Jumps, as a drag of the thumb of a scroll bar does, until the row of a place is in sight. */
const jumpTo = async (host: HTMLElement, place: number): Promise<void> => {
  for (let tries = 0; tries < 12 && !isSeen(host, place); tries += 1) {
    const [top] = seenRows(host);
    const height = top?.getBoundingClientRect().height ?? 0;
    regionOf(host).scrollTop += (place - (top ? placeOf(top) : 0) - 2) * height;
    await painted();
  }
};

/**
 * Scrolls by less than what is in sight, one step after another, until `there` says so or nothing
 * moves, and looks at each step.
 */
const scrollBy = async (
  host: HTMLElement,
  step: number,
  there: () => boolean,
  look: () => void = () => {},
): Promise<void> => {
  const region = regionOf(host);
  for (let steps = 0; steps < 100 && !there(); steps += 1) {
    const before = region.scrollTop;
    region.scrollTop += step;
    await painted();
    look();
    if (region.scrollTop === before) {
      return;
    }
  }
};

const toShare = async (host: HTMLElement, share: number): Promise<void> => {
  const region = regionOf(host);
  region.scrollTop = (region.scrollHeight - region.clientHeight) * share;
  await painted();
};

/** To the end, again while the height of what is there changes as rows are measured. */
const toEnd = async (host: HTMLElement): Promise<void> => {
  for (let tries = 0; tries < 4; tries += 1) {
    await toShare(host, 1);
  }
};

interface Loans {
  readonly here: number;
  readonly total?: TableTotal;
  readonly words?: Words;
  /** How many times the app answers at once, with only the page asked for, in the stead of its rows. */
  readonly answers?: number;
}

/**
 * The app around the table: it has some rows, keeps what it is asked for, and gives a page when a test
 * says that it has come, or at once if the test says so.
 */
const appWithALongTable = async ({ here, total, words = plain, answers = 0 }: Loans) => {
  await page.viewport(800, 700);
  const first = shallowRef(0);
  const rows = shallowRef(rowsFrom(0, here, words));
  const whole = shallowRef(total);
  const order = shallowRef<TableOrder>();
  const asked: TableRange[] = [];
  const askRange = (range: TableRange): void => {
    asked.push(range);
    if (asked.length <= answers) {
      first.value = range.first;
      rows.value = rowsFrom(range.first, range.count, words);
    }
  };
  const host = await inPage(
    () =>
      h(TableBlock, {
        name: "Loans",
        columns: COLUMNS,
        rows: rows.value,
        first: first.value,
        total: whole.value,
        order: order.value,
        texts: { empty: "No loans yet", waiting: WAITING },
        onAskRange: askRange,
      }),
    { width: "600px" },
  );
  await rest();
  /** The rows from a place come, in the stead of those that were here. */
  const give = async (from: number, count: number, given: Words = words): Promise<void> => {
    first.value = from;
    rows.value = rowsFrom(from, count, given);
    await nextTick();
  };
  return { host, asked, give, whole, order };
};

const known = (count: number): TableTotal => ({ kind: "known", count });

const rowCount = (host: HTMLElement): string =>
  host.querySelector("table")?.getAttribute("aria-rowcount") ?? "not said";

const atMost100 = (host: HTMLElement): boolean => dataRows(host).length <= 100;

/** Whether the rows in the page follow one another by their places, and each says what is of it. */
const placesHold = (host: HTMLElement, here: number): boolean => {
  const drawn = dataRows(host);
  const [top] = drawn;
  return (
    top !== undefined &&
    drawn.every((row, index) => {
      const place = placeOf(row);
      const words = place < here ? `Book ${place + 1}M. Costa` : WAITING;
      return place === placeOf(top) + index && row.textContent.includes(words);
    })
  );
};

/** The names of the columns that are seen in the region, over whatever scrolls under them. */
const namesInSight = (host: HTMLElement): string[] => {
  const region = regionOf(host).getBoundingClientRect();
  return every("thead th", host)
    .filter((head) => {
      const box = head.getBoundingClientRect();
      const onTop = document.elementFromPoint(box.left + 4, box.top + box.height / 2);
      return isInside(box, region) && head.contains(onTop);
    })
    .map((head) => head.textContent.trim());
};

test("Long table", async () => {
  const { host } = await appWithALongTable({ here: 200, total: known(100_000) });
  const look = () => ({
    atMost100: atMost100(host),
    rows: rowCount(host),
    names: namesInSight(host),
    places: placesHold(host, 200),
  });
  const beginning = { ...look(), there: isSeen(host, 0) };
  await toShare(host, 0.5);
  const [top] = seenRows(host);
  const place = top ? placeOf(top) : Number.NaN;
  const middle = { ...look(), there: place > 40_000 && place < 60_000 };
  await toEnd(host);
  const end = { ...look(), there: isSeen(host, 99_999) };

  const each = {
    atMost100: true,
    rows: "100001",
    names: ["Title", "Author"],
    places: true,
    there: true,
  };
  expect([beginning, middle, end]).toEqual([each, each, each]);
});

test("Rows given all at once", async () => {
  const { host, asked } = await appWithALongTable({ here: 1000 });

  await toShare(host, 0.5);
  await rest();
  const [top] = seenRows(host);
  const place = top ? placeOf(top) : Number.NaN;

  expect({
    inTheMiddle: place > 400 && place < 600,
    there: seenRows(host).length > 5 && placesHold(host, 1000),
    asked,
    atMost100: atMost100(host),
    rows: rowCount(host),
  }).toEqual({ inTheMiddle: true, there: true, asked: [], atMost100: true, rows: "1001" });
});

/** Every third row has a text of four lines or more. */
const twoHeights: Words = (place) => [
  `Book ${place + 1}`,
  place % 3 === 0 ? "A journey around the world, told day by day. ".repeat(9) : "M. Costa",
];

/** What is wrong with the rows as they lie: a text outside its cell, or a row over another. */
const faultsOfRows = (host: HTMLElement): string[] => {
  const drawn = dataRows(host);
  const cut = drawn.flatMap((row) =>
    every(":scope > *", row)
      .filter((cell) => !isInside(wordsOf(cell), cell.getBoundingClientRect()))
      .map(() => `cut at ${placeOf(row)}`),
  );
  const over = drawn.slice(1).flatMap((row, index) => {
    const above = drawn[index]?.getBoundingClientRect().bottom ?? 0;
    return row.getBoundingClientRect().top < above - 0.5 ? [`over at ${placeOf(row)}`] : [];
  });
  return [...cut, ...over];
};

const linesOfCell = (row: HTMLElement | undefined, index: number): number => {
  const text = row?.querySelectorAll(":scope > * bdi").item(index);
  return text ? linesOf(text) : 0;
};

/** Where a row is in its region. */
const offsetOf = (host: HTMLElement, row: HTMLElement | undefined): number =>
  Math.round(
    (row?.getBoundingClientRect().top ?? Number.NaN) - regionOf(host).getBoundingClientRect().top,
  );

test("Rows of two heights", async () => {
  const { host } = await appWithALongTable({ here: 600, words: twoHeights });
  const at = offsetOf(host, rowAt(host, 0));
  const tall = linesOfCell(rowAt(host, 0), 1) >= 4;
  const faults = new Set<string>();
  const look = (): void => {
    for (const fault of faultsOfRows(host)) {
      faults.add(fault);
    }
  };

  await scrollBy(host, 350, () => isSeen(host, 299), look);
  const reached = isSeen(host, 299);
  await scrollBy(host, -350, () => regionOf(host).scrollTop === 0, look);
  await rest();

  expect({
    tall,
    reached,
    faults: [...faults],
    atMost100: atMost100(host),
    firstRowMoved: offsetOf(host, rowAt(host, 0)) - at,
  }).toEqual({ tall: true, reached: true, faults: [], atMost100: true, firstRowMoved: 0 });
});

/** From row 200 on, a title and an author that are much longer than the first ones. */
const longerLater: Words = (place) =>
  place < 200
    ? plain(place)
    : [
        `Book ${place + 1}, or the long journey of the travellers around the whole world`.repeat(2),
        "Jules Verne and those who told it again after him",
      ];

const columnWidths = (host: HTMLElement): number[] =>
  every("thead th", host).map((head) => Math.round(head.getBoundingClientRect().width));

test("Width of the columns", async () => {
  const { host } = await appWithALongTable({ here: 600, words: longerLater });
  const before = columnWidths(host);

  await jumpTo(host, 399);
  await rest();

  expect({
    reached: isSeen(host, 399),
    widths: columnWidths(host),
    longerTake: linesOfCell(rowAt(host, 399), 0) > 1,
  }).toEqual({ reached: true, widths: before, longerTake: true });
});

test("Scroll to the next page", async () => {
  const { host, asked } = await appWithALongTable({ here: 100, total: known(1000) });
  const atFirst = [...asked];

  await scrollBy(host, 300, () => isSeen(host, 104));
  await rest();
  const row = rowAt(host, 104);

  expect({
    atFirst,
    asked,
    inSight: isSeen(host, 104),
    says: row?.textContent.includes(WAITING),
    height: Math.round(row?.getBoundingClientRect().height ?? 0) > 20,
  }).toEqual({
    atFirst: [],
    asked: [{ first: 100, count: 100 }],
    inSight: true,
    says: true,
    height: true,
  });
});

test("Far place", async () => {
  const { host, asked } = await appWithALongTable({ here: 100, total: known(100_000) });

  for (const share of [0.1, 0.25, 0.4, 0.55, 0.8, 1, 0.9, 0.7]) {
    await toShare(host, share);
  }
  await jumpTo(host, 70_049);
  await rest();

  expect({ stopped: isSeen(host, 70_049), asked }).toEqual({
    stopped: true,
    asked: [{ first: 70_000, count: 100 }],
  });
});

/** What is in sight: whether each row there waits or has its words, and where the first one is. */
const sight = (host: HTMLElement) => {
  const seen = seenRows(host);
  const [top] = seen;
  const all = (holds: (row: HTMLElement) => boolean): boolean =>
    seen.length > 5 && seen.every(holds);
  return {
    waiting: all((row) => row.textContent.includes(WAITING)),
    there: all((row) => row.textContent.includes(`Book ${placeOf(row) + 1}M. Costa`)),
    at: top ? `${placeOf(top)} at ${offsetOf(host, top)}` : "nothing in sight",
  };
};

test("Rows that come late", async () => {
  const { host, asked, give } = await appWithALongTable({ here: 100, total: known(1000) });
  await jumpTo(host, 320);
  await rest();
  await jumpTo(host, 720);
  await rest();
  const stopped = sight(host);

  await give(300, 100);
  await rest();
  const afterFirst = sight(host);
  await give(700, 100);
  await rest();
  const afterSecond = sight(host);

  const waiting = { waiting: true, there: false, at: stopped.at };
  expect({ asked, afterFirst, afterSecond }).toEqual({
    asked: [
      { first: 300, count: 100 },
      { first: 700, count: 100 },
    ],
    afterFirst: waiting,
    afterSecond: { waiting: false, there: true, at: stopped.at },
  });
});

/** How many times the page that was asked for the most was asked for. */
const mostTimes = (asked: readonly TableRange[]): number =>
  Math.max(0, ...asked.map(({ first }) => asked.filter((other) => other.first === first).length));

test("Page that takes the place of the one before", async () => {
  // The app stops answering at some point, so that asking back and forth ends.
  const { host, asked } = await appWithALongTable({ here: 100, total: known(1000), answers: 10 });
  await jumpTo(host, 80);
  await rest();
  const height = seenRows(host)[0]?.getBoundingClientRect().height ?? 0;
  const moveOn = async (rows: number): Promise<void> => {
    regionOf(host).scrollTop += rows * height;
    await rest();
  };

  await moveOn(15);
  const places = seenRows(host).map(placeOf);
  const stopped = [...asked];
  await vi.advanceTimersByTimeAsync(10_000);
  await painted();
  const later = asked.length - stopped.length;
  await moveOn(35);

  expect({
    bothPages: places.some((place) => place < 100) && places.some((place) => place >= 100),
    mostTimes: mostTimes(stopped),
    later,
    again: asked.slice(stopped.length),
    there: sight(host).there,
  }).toEqual({
    bothPages: true,
    mostTimes: 1,
    later: 0,
    again: [{ first: 100, count: 100 }],
    there: true,
  });
});

/** The first place of each page that was asked for, in the order in which they were. */
const pagesAsked = (asked: readonly TableRange[]): number[] =>
  asked.flatMap(({ first, count }) =>
    Array.from({ length: count / 100 }, (_page, index) => first + index * 100),
  );

test("Slow scroll with an app that answers late", async () => {
  const { host, asked, give } = await appWithALongTable({ here: 100, total: known(1000) });
  const scrollTo = async (place: number): Promise<void> => {
    await scrollBy(host, 300, () => isSeen(host, place));
    await rest();
  };

  // Each page comes when the scroll is already over the one after it.
  await scrollTo(104);
  await scrollTo(204);
  await give(0, 200);
  await rest();
  await scrollTo(304);
  await give(0, 300);
  await rest();

  expect({ reached: isSeen(host, 304), pages: pagesAsked(asked) }).toEqual({
    reached: true,
    pages: [100, 200, 300],
  });
});

test("Another order while the first page waits", async () => {
  const { asked, order } = await appWithALongTable({ here: 0, total: known(1000) });
  const before = [...asked];

  order.value = { column: "title", direction: "descending" };
  await rest();

  expect({ before, asked }).toEqual({
    before: [{ first: 0, count: 100 }],
    asked: [
      { first: 0, count: 100 },
      { first: 0, count: 100 },
    ],
  });
});

test("Total that is under the rows given", async () => {
  const { host } = await appWithALongTable({ here: 1000, total: known(500) });

  await toEnd(host);
  await rest();

  expect({
    lastPlace: rowAt(host, 999)?.getAttribute("aria-rowindex"),
    rows: rowCount(host),
  }).toEqual({ lastPlace: "1001", rows: "1001" });
});

test("Total that is not known", async () => {
  const { host, asked, give, whole } = await appWithALongTable({
    here: 100,
    total: { kind: "unknown" },
  });
  await toEnd(host);
  await rest();
  const before = {
    asked: [...asked],
    rows: rowCount(host),
    waits: rowAt(host, 100)?.textContent.includes(WAITING),
  };

  const region = regionOf(host);
  const at = region.scrollTop;
  whole.value = known(140);
  await give(0, 140);
  await rest();
  // A table that is long stays long, though all its rows are here now.
  const stayed = {
    region: regionOf(host) === region && region !== host,
    scrolled: region.scrollTop - at,
  };
  await toEnd(host);
  await rest();

  expect({
    before,
    stayed,
    after: {
      asked,
      atMost100: atMost100(host),
      rows: rowCount(host),
      last: isSeen(host, 139) && rowAt(host, 139)?.textContent.includes("Book 140"),
      beyond: rowAt(host, 140) !== undefined,
    },
  }).toEqual({
    before: { asked: [{ first: 100, count: 100 }], rows: "-1", waits: true },
    stayed: { region: true, scrolled: 0 },
    after: {
      asked: [{ first: 100, count: 100 }],
      atMost100: true,
      rows: "141",
      last: true,
      beyond: false,
    },
  });
});

test("Another order in a long table", async () => {
  const { host, asked, give, order } = await appWithALongTable({
    here: 200,
    total: known(100_000),
  });
  await jumpTo(host, 5040);
  await rest();
  await give(5000, 100);
  await rest();
  const was = isSeen(host, 5040) && regionOf(host).scrollTop > 0;

  order.value = { column: "title", direction: "descending" };
  await give(0, 200, (place) => [`Book ${100_000 - place}`, "M. Costa"]);
  await rest();

  expect({
    was,
    asked,
    scrolled: regionOf(host).scrollTop,
    first: isSeen(host, 0) && rowAt(host, 0)?.textContent.includes("Book 100000"),
  }).toEqual({ was: true, asked: [{ first: 5000, count: 100 }], scrolled: 0, first: true });

  // The same page of another order is other rows.
  await jumpTo(host, 5040);
  await rest();
  expect(asked).toEqual([
    { first: 5000, count: 100 },
    { first: 5000, count: 100 },
  ]);
});
