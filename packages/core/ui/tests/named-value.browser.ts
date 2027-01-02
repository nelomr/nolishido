// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// A value that is known by a name, as a browser lays it out and takes its keys.
import { afterEach, expect, test, vi } from "vite-plus/test";
import { page, userEvent } from "vite-plus/test/browser";
import { h, ref } from "vue";

import NamedValue from "../src/atoms/named-value.vue";
import { FieldRow } from "../src/index.ts";
import {
  boxesAfter,
  drawn,
  every,
  inPage,
  isInWindow,
  nth,
  one,
  passes,
  stateOf,
  usePage,
} from "./in-page.ts";

usePage();
afterEach(() => {
  vi.restoreAllMocks();
});

/** 75 characters with one dot and no space. */
const VALUE = `${"a1".repeat(20)}.${"b2".repeat(17)}`;
const LINE = "The library calls it “Atlas”.";
const WHOLE = "Atlas, show its whole value";

const propsOf = (name: string, value: string) => ({
  name,
  value,
  label: `${name}, show its whole value`,
  copyLabel: "Copy",
  copiedLabel: "Copied",
});

const named = (name = "Atlas", value = VALUE) =>
  h(NamedValue, propsOf(name, value), { default: () => LINE });

/** The button of the one name that a place holds, and what it opens. */
const partsIn = (host: ParentNode) => {
  expect(every("button[aria-expanded]", host)).toHaveLength(1);
  const button = one("button[aria-expanded]", HTMLButtonElement, host);
  const opens = button.getAttribute("aria-controls") ?? "";
  return { button, box: one(`#${CSS.escape(opens)}`, HTMLElement, host) };
};

/** The button in an open box, which copies the value. */
const copyIn = (box: ParentNode): HTMLElement => {
  expect(every("button", box)).toHaveLength(1);
  return one("button", HTMLButtonElement, box);
};

/** An element whose whole text is this one, and no element inside it holds it all. */
const holderOf = (text: string, within: ParentNode): HTMLElement | undefined =>
  every("*", within).findLast((element) => element.textContent.trim() === text);

/** How far down each character of an element is drawn. */
const topsOf = (element: Element): number[] => {
  const walker = document.createTreeWalker(element, NodeFilter.SHOW_TEXT);
  const tops: number[] = [];
  const range = document.createRange();
  for (let node = walker.nextNode(); node !== null; node = walker.nextNode()) {
    for (let index = 0; index < (node.textContent ?? "").length; index += 1) {
      range.setStart(node, index);
      range.setEnd(node, index + 1);
      tops.push(Math.round(range.getBoundingClientRect().top));
    }
  }
  return tops;
};

const opened = async () => {
  const host = await inPage(() => named(), { width: "600px" });
  const parts = partsIn(host);
  await userEvent.click(parts.button);
  await passes(0);
  return { host, ...parts };
};

test("Whole value of a name", async () => {
  await page.viewport(800, 600);
  const rows = () =>
    h("dl", [
      h(FieldRow, { label: "Shelf" }, { default: () => [named(), h("br"), "on the first floor"] }),
      h(FieldRow, { label: "Copies", value: "Three" }),
    ]);
  const host = await inPage(rows, { width: "700px" });
  const { button, box } = partsIn(host);
  const closed = { state: stateOf(button, box), says: button.textContent.trim() };

  const moved = await boxesAfter([...every(".field-row, dt, dd", host), button], async () => {
    await userEvent.click(button);
    await passes(0);
  });

  const bounds = box.getBoundingClientRect();
  const value = holderOf(VALUE, box);
  const tops = value === undefined ? [] : topsOf(value);
  await expect.element(button).toHaveAccessibleName(WHOLE);
  expect({
    closed,
    state: stateOf(button, box),
    characters: value?.textContent.trim().length,
    line: box.textContent.includes(LINE),
    underItsRow: bounds.top >= nth(".field-row", 0).getBoundingClientRect().bottom - 0.5,
    inWindow: isInWindow(box),
    asWideAsAHelpOfAName: bounds.width <= 27 * 16 + 0.5,
    upToTheDotOnOneLine: tops[0] === tops[40],
    afterTheDotOnTheNext: (tops[41] ?? 0) > (tops[40] ?? 0),
    moved,
  }).toEqual({
    closed: { state: "closed", says: "Atlas" },
    state: "open",
    characters: 75,
    line: true,
    underItsRow: true,
    inWindow: true,
    asWideAsAHelpOfAName: true,
    upToTheDotOnOneLine: true,
    afterTheDotOnTheNext: true,
    moved: [],
  });
});

test("Value that is copied", async () => {
  await page.viewport(800, 600);
  const { host, box } = await opened();
  const clipboard: string[] = [];
  // Set once the page has been used, since what drives it can put a clipboard of its own.
  vi.spyOn(navigator.clipboard, "writeText").mockImplementation((text) => {
    clipboard.push(text);
    return Promise.resolve();
  });
  const copy = copyIn(box);
  // A screen reader announces only what changes in a region that was there before.
  const announcing = every('[aria-live="polite"], [role="status"]', host);
  const says = () => copyIn(box).innerText.trim();
  const announced = () => announcing.some((region) => region.textContent.includes("Copied"));
  const before = { says: says(), announced: announced() };

  await userEvent.click(copy);
  await passes(0);
  const atOnce = { says: says(), announced: announced() };
  await passes(1999);
  const at1999 = says();
  await passes(1);

  expect({ clipboard, before, atOnce, at1999, at2000: says() }).toEqual({
    clipboard: [VALUE],
    before: { says: "Copy", announced: false },
    atOnce: { says: "Copied", announced: true },
    at1999: "Copied",
    at2000: "Copy",
  });
});

/** Runs with no clipboard in the page, as in one that is not secure. */
const withNoClipboard = async <Made>(act: () => Promise<Made>): Promise<Made> => {
  const held = [navigator, Navigator.prototype].flatMap((holder) => {
    const property = Object.getOwnPropertyDescriptor(holder, "clipboard");
    return property === undefined ? [] : [{ holder, property }];
  });
  for (const { holder } of held) {
    Reflect.deleteProperty(holder, "clipboard");
  }
  try {
    return await act();
  } finally {
    for (const { holder, property } of held) {
      Object.defineProperty(holder, "clipboard", property);
    }
  }
};

/** What is said and what is selected after a press on the button that copies. */
const afterCopying = async (box: HTMLElement, press: (copy: HTMLElement) => unknown) => {
  window.getSelection()?.removeAllRanges();
  await press(copyIn(box));
  await passes(0);
  return {
    says: copyIn(box).innerText.trim(),
    saysCopiedAnywhere: box.textContent.includes("Copied"),
    selected: window.getSelection()?.toString().trim(),
  };
};

/** The words of an app for the button, before and after it copies, in several languages. */
const COPY_WORDS = [
  ["Copy", "Copied"],
  ["Copiar", "Copiado al portapapeles"],
  ["In die Zwischenablage kopieren", "Kopiert"],
  ["نسخ", "تم النسخ إلى الحافظة"],
] as const;

test("Button that keeps its box", async () => {
  await page.viewport(800, 600);

  const seen = [];
  for (const [copyLabel, copiedLabel] of COPY_WORDS) {
    const props = { ...propsOf("Atlas", VALUE), copyLabel, copiedLabel };
    const host = await inPage(() => h(NamedValue, props), { width: "600px" });
    const { button, box } = partsIn(host);
    await userEvent.click(button);
    await passes(0);
    // Set once the page has been used, since what drives it can put a clipboard of its own.
    vi.spyOn(navigator.clipboard, "writeText").mockResolvedValue();
    const copy = copyIn(box);

    const whenCopied = await boxesAfter([copy], async () => {
      await userEvent.click(copy);
      await passes(0);
    });
    const said = copy.innerText.trim();
    await expect.element(copy).toHaveAccessibleName(copiedLabel);
    const afterwards = await boxesAfter([copy], () => passes(2000));

    seen.push({ said, whenCopied, afterwards, saysAgain: copy.innerText.trim() });
    await userEvent.click(button);
  }

  expect(seen).toEqual(
    COPY_WORDS.map(([copyLabel, copiedLabel]) => ({
      said: copiedLabel,
      whenCopied: [],
      afterwards: [],
      saysAgain: copyLabel,
    })),
  );
});

test("Value that cannot be copied", async () => {
  await page.viewport(800, 600);
  const first = await opened();
  const refusal = vi
    .spyOn(navigator.clipboard, "writeText")
    .mockImplementation(() => Promise.reject(new DOMException("Refused", "NotAllowedError")));
  const refused = await afterCopying(first.box, (copy) => userEvent.click(copy));
  const second = await opened();

  const missing = await withNoClipboard(async () => ({
    // Pressed by a script, since what drives the page can put a clipboard of its own back.
    ...(await afterCopying(second.box, (copy) => copy.click())),
    stillNone: !("clipboard" in navigator),
  }));

  const kept = { says: "Copy", saysCopiedAnywhere: false, selected: VALUE };
  expect({ asked: refusal.mock.calls.length, refused, missing }).toEqual({
    asked: 1,
    refused: kept,
    missing: { ...kept, stillNone: true },
  });
});

test("Name that is markup, or from right to left", async () => {
  await page.viewport(800, 600);
  const names = ["<b>Atlas</b>", "أطلس"];
  const host = await inPage(
    () => names.map((name) => h("p", ["Kept in ", named(name, name), " 3 copies"])),
    { width: "600px" },
  );

  const drawn = [];
  for (const [index, line] of every("p", host).entries()) {
    const name = names[index] ?? "";
    const { button, box } = partsIn(line);
    await userEvent.click(button);
    await passes(0);
    const around = [...line.childNodes]
      .filter((node) => node.nodeType === Node.TEXT_NODE && node.textContent?.trim() !== "")
      .map((node) => {
        const range = document.createRange();
        range.selectNodeContents(node);
        return range.getBoundingClientRect();
      });
    const bounds = button.getBoundingClientRect();
    const holders = every("*", line).filter(
      (element) => element.textContent === name && element.children.length === 0,
    );
    drawn.push({
      state: stateOf(button, box),
      button: button.innerText.trim(),
      value: holderOf(name, box) !== undefined,
      isolated: holders.length >= 2 && holders.every((element) => element.closest("bdi") !== null),
      elementsFromTheName: every("b", line).length,
      wordsBefore: (around[0]?.right ?? Number.NaN) <= bounds.left + 0.5,
      wordsAfter: (around.at(-1)?.left ?? Number.NaN) >= bounds.right - 0.5,
    });
  }

  expect(drawn).toEqual(
    names.map((name) => ({
      state: "open",
      button: name,
      value: true,
      isolated: true,
      elementsFromTheName: 0,
      wordsBefore: true,
      wordsAfter: true,
    })),
  );
});

test("Name opens and closes as a hint does", async () => {
  await page.viewport(800, 600);
  const part = ref<{ focus: () => void }>();
  const host = await inPage(
    () => [
      h(NamedValue, { ref: part, ...propsOf("Atlas", VALUE) }),
      h("p", { style: { marginTop: "200px" } }, "Opening hours"),
    ],
    { width: "600px" },
  );
  const { button, box } = partsIn(host);
  const now = () => stateOf(button, box);

  part.value?.focus();
  await passes(1000);
  const focused = { onTheName: document.activeElement === button, state: now() };
  await userEvent.hover(button);
  await passes(119);
  const at119 = now();
  await passes(1);
  const at120 = now();
  await userEvent.unhover(button);
  await passes(299);
  const goneFor299 = now();
  await passes(1);
  const goneFor300 = now();
  await userEvent.click(button);
  await userEvent.unhover(button);
  await passes(1000);
  const pressed = now();
  await userEvent.keyboard("{Escape}");
  await passes(0);
  const escaped = { onTheName: document.activeElement === button, state: now() };
  await userEvent.click(button);
  await userEvent.click(one("p", HTMLParagraphElement, host));
  await passes(0);
  const pressedElsewhere = now();

  expect({
    focused,
    at119,
    at120,
    goneFor299,
    goneFor300,
    pressed,
    escaped,
    pressedElsewhere,
  }).toEqual({
    focused: { onTheName: true, state: "closed" },
    at119: "closed",
    at120: "open",
    goneFor299: "open",
    goneFor300: "closed",
    pressed: "open",
    escaped: { onTheName: true, state: "closed" },
    pressedElsewhere: "closed",
  });
});

test("Value in use when the pointer leaves", async () => {
  await page.viewport(800, 600);
  /**
   * In a page of its own: the value is opened by the pointer with the focus in its name, used, left by
   * the pointer for a second, and then something else is pressed.
   */
  const leftAfter = async (use: (copy: HTMLElement) => Promise<unknown>) => {
    const host = await inPage(
      () => [named(), h("p", { style: { marginTop: "200px" } }, "Opening hours")],
      { width: "600px" },
    );
    const { button, box } = partsIn(host);
    button.focus();
    await userEvent.hover(button);
    await passes(120);
    const byThePointer = stateOf(button, box);
    window.getSelection()?.removeAllRanges();
    const copy = copyIn(box);

    await use(copy);
    await userEvent.unhover(copy);
    await passes(1000);
    const left = {
      state: stateOf(button, box),
      onCopy: document.activeElement === copy,
      selected: window.getSelection()?.toString().trim(),
    };
    await userEvent.click(one("p", HTMLParagraphElement, host));
    await passes(0);
    return { byThePointer, ...left, afterAPressElsewhere: stateOf(button, box) };
  };

  const tabbed = await leftAfter(() => userEvent.tab());
  const pressed = await leftAfter(async (copy) => {
    // Set once the page has been used, since what drives it can put a clipboard of its own.
    vi.spyOn(navigator.clipboard, "writeText").mockImplementation(() =>
      Promise.reject(new DOMException("Refused", "NotAllowedError")),
    );
    await userEvent.click(copy);
    await passes(0);
  });

  const kept = { byThePointer: "open", state: "open", afterAPressElsewhere: "closed" };
  // Only the walk with Tab asks where the focus is: a press gives a button none in every engine.
  expect({ tabbed, pressed: { ...pressed, onCopy: undefined } }).toEqual({
    tabbed: { ...kept, selected: "", onCopy: true },
    pressed: { ...kept, selected: VALUE },
  });
});

/** A line long enough for the whole of what is open to be higher than the room under a tall row. */
const LONG_LINE =
  "The library calls it “Atlas”, and the archive of the city lists it by that name. " +
  "The catalogue of the branch on the second floor keeps it under the same name.";

test("Name in a very tall row", async () => {
  await page.viewport(800, 400);
  const names = Array.from({ length: 12 }, (_, index) =>
    h("div", h(NamedValue, propsOf(`Atlas ${index + 1}`, VALUE), { default: () => LONG_LINE })),
  );
  const tall = () => h("div", { style: { height: "242px" } }, names);
  const host = await inPage(() => h("dl", h(FieldRow, { label: "Shelf" }, { default: tall })), {
    width: "700px",
  });
  expect(every("button[aria-expanded]", host)).toHaveLength(12);
  const sixth = nth("button[aria-expanded]", 5);
  const box = one(`#${CSS.escape(sixth.getAttribute("aria-controls") ?? "")}`, HTMLElement, host);

  await userEvent.click(sixth);
  await passes(0);

  const [bounds, row] = [box, nth(".field-row", 0)].map((part) => part.getBoundingClientRect());
  const high = box.scrollHeight;
  expect({
    rowHeight: Math.round(row?.height ?? 0),
    // It fits neither over the row, at the top of the window, nor under it.
    fitsByItsRow: (row?.bottom ?? 0) + high <= document.documentElement.clientHeight,
    state: stateOf(sixth, box),
    whole: isInWindow(box) && high <= box.clientHeight,
    underThatName: Math.round((bounds?.top ?? 0) - sixth.getBoundingClientRect().bottom),
  }).toEqual({
    rowHeight: 250,
    fitsByItsRow: false,
    state: "open",
    whole: true,
    underThatName: 4,
  });
});

test("Value in use when another opens", async () => {
  await page.viewport(800, 600);
  const host = await inPage(
    () => [
      named(),
      h("div", { style: { height: "300px" } }),
      named("Borealis"),
      h("div", { style: { height: "900px" } }),
    ],
    { width: "600px" },
  );
  expect(every("button[aria-expanded]", host)).toHaveLength(2);
  const [first, second] = [nth("button[aria-expanded]", 0), nth("button[aria-expanded]", 1)];
  const openedBy = (button: HTMLElement): HTMLElement =>
    one(`#${CSS.escape(button.getAttribute("aria-controls") ?? "")}`, HTMLElement, host);
  await userEvent.click(first);
  await passes(0);
  await userEvent.tab();
  const copy = copyIn(openedBy(first));
  const onCopy = document.activeElement === copy;
  // The page is further on: the first name is over the window, and what it opened is still in sight.
  window.scrollBy({ top: first.getBoundingClientRect().bottom + 4, behavior: "instant" });
  await drawn();
  const inSight = { name: isInWindow(first), copy: isInWindow(copy) };
  const scrolled = window.scrollY;

  await userEvent.hover(second);
  await passes(120);
  await drawn();

  expect({
    onCopy,
    inSight,
    open: [stateOf(first, openedBy(first)), stateOf(second, openedBy(second))],
    focusOnTheFirstName: document.activeElement === first,
    moved: window.scrollY - scrolled,
  }).toEqual({
    onCopy: true,
    inSight: { name: false, copy: true },
    open: ["closed", "open"],
    focusOnTheFirstName: true,
    moved: 0,
  });
});
