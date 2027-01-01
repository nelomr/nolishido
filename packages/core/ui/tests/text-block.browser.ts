// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The lines of a block of text, as a browser shows them.
import { expect, test } from "vite-plus/test";
import { page } from "vite-plus/test/browser";
import { h } from "vue";

import { TextBlock, type TextPiece } from "../src/index.ts";
import { every, inPage, linesOf, scrollsSideways, usePage } from "./in-page.ts";

usePage();

const words = (text: string): TextPiece => ({ kind: "words", text });

const value = (text: string): TextPiece => ({ kind: "value", text, form: "text" });

/** A block of one sentence, in a place 600 px wide. */
const sentence = async (...pieces: readonly TextPiece[]): Promise<HTMLElement> => {
  await page.viewport(800, 600);
  return inPage(() => h(TextBlock, { lines: [{ kind: "sentence", pieces }] }), { width: "600px" });
};

const textNodes = (root: Node): Node[] =>
  [...root.childNodes].flatMap((node) =>
    node.nodeType === Node.TEXT_NODE ? [node] : textNodes(node),
  );

/** The texts that are seen heavier than the lightest one of the block. */
const heavier = (host: HTMLElement): string[] => {
  const runs = textNodes(host)
    .filter((node) => (node.textContent ?? "").trim() !== "")
    .map((node) => ({
      text: node.textContent ?? "",
      weight: Number(getComputedStyle(node.parentElement ?? host).fontWeight),
    }));
  const lightest = Math.min(...runs.map(({ weight }) => weight));
  return runs.filter(({ weight }) => weight > lightest).map(({ text }) => text);
};

const ISOLATE = 'bdi, [dir="auto"]';

/** What the isolates hold that have no other isolate inside. */
const isolatedAlone = (host: HTMLElement): string[] =>
  every(ISOLATE, host)
    .filter((element) => element.querySelector(ISOLATE) === null)
    .map((element) => element.textContent);

test("Sentence with a value", async () => {
  const host = await sentence(words("Books on loan: "), value("12"));

  expect({
    reads: host.innerText.trim(),
    heavier: heavier(host),
    isolatedAlone: isolatedAlone(host),
  }).toEqual({ reads: "Books on loan: 12", heavier: ["12"], isolatedAlone: ["12"] });
});

test("Value that copies the words around it", async () => {
  const copy = "Atlas: 9 copies, Maps";
  const host = await sentence(value(copy), words(": 1 copy"));

  expect({
    reads: host.innerText.trim(),
    heavier: heavier(host),
    isolatedAlone: isolatedAlone(host),
  }).toEqual({ reads: `${copy}: 1 copy`, heavier: [copy], isolatedAlone: [copy] });
});

test("Nothing to say", async () => {
  await page.viewport(800, 600);
  /** Where what follows is, in a column with a gap, with what goes between. */
  const followingAt = async (between: ReturnType<typeof h>[]) => {
    const host = await inPage(() => [h("p", "Loans"), ...between, h("p", "Renewals")], {
      display: "flex",
      "flex-direction": "column",
      gap: "20px",
    });
    const following = every("p", host).at(-1);
    return {
      top: (following?.getBoundingClientRect().top ?? 0) - host.getBoundingClientRect().top,
      lists: every("ul, ol", host).length,
    };
  };

  const without = await followingAt([]);
  const withTheBlock = await followingAt([h(TextBlock, { lines: [] })]);

  expect(withTheBlock).toEqual({ top: without.top, lists: 0 });
});

/** Where a part of what the block reads is drawn, if it is there. */
const boxOf = (host: HTMLElement, part: string): DOMRect | undefined => {
  const nodes = textNodes(host);
  const start = nodes
    .map((node) => node.textContent ?? "")
    .join("")
    .indexOf(part);
  const placeOf = (offset: number): [Node, number] | undefined => {
    let before = 0;
    for (const node of nodes) {
      const { length } = node.textContent ?? "";
      if (offset <= before + length) {
        return [node, offset - before];
      }
      before += length;
    }
    return undefined;
  };
  // One after the start, so that a part is not taken to begin where the node before it ends.
  const [from, to] = [placeOf(start + 1), placeOf(start + part.length)];
  if (start === -1 || from === undefined || to === undefined) {
    return undefined;
  }
  const range = document.createRange();
  range.setStart(from[0], from[1] - 1);
  range.setEnd(...to);
  return range.getBoundingClientRect();
};

/** The parts that are found, from the left of the page to its right. */
const fromTheLeft = (host: HTMLElement, parts: readonly string[]): string[] =>
  parts
    .flatMap((part) => {
      const box = boxOf(host, part);
      return box === undefined ? [] : [{ part, left: box.left }];
    })
    .toSorted((one, other) => one.left - other.left)
    .map(({ part }) => part);

const linesUsed = (host: HTMLElement, parts: readonly string[]): number =>
  new Set(parts.flatMap((part) => boxOf(host, part)?.top ?? []).map((top) => Math.round(top / 8)))
    .size;

test("Value from right to left", async () => {
  const reader = "قارئ 7";
  const host = await sentence(words("Last reader: "), value(reader), words(", 3 loans"));
  const parts = ["Last reader:", reader, ",", "3", "loans"];

  expect({ across: fromTheLeft(host, parts), lines: linesUsed(host, parts) }).toEqual({
    across: parts,
    lines: 1,
  });
});

test("Line from right to left", async () => {
  const [before, after] = ["الكتب المعارة:", "في الفرع"];
  const host = await sentence(words(`${before} `), value("12"), words(` ${after}`));
  const parts = [before, "12", after];
  const beginsAt = boxOf(host, before)?.right ?? 0;

  expect({
    across: fromTheLeft(host, parts),
    lines: linesUsed(host, parts),
    fromTheRightSide: Math.round(host.getBoundingClientRect().right - beginsAt),
  }).toEqual({ across: parts.toReversed(), lines: 1, fromTheRightSide: 0 });
});

/** The characters of a text one by one; those of these tests are one code unit each. */
const charactersOf = (text: string): string[] =>
  Array.from({ length: text.length }, (_character, at) => text.charAt(at));

/** The characters that are seen in one line, from left to right. Hidden ones and spaces take none. */
const seenInOneLine = (host: HTMLElement): string =>
  textNodes(host)
    .flatMap((node) =>
      charactersOf(node.textContent ?? "").map((character, at) => {
        const range = document.createRange();
        range.setStart(node, at);
        range.setEnd(node, at + 1);
        return { character, left: range.getBoundingClientRect().left };
      }),
    )
    .filter(({ character }) => !/[\s\p{Cf}]/u.test(character))
    .toSorted((one, other) => one.left - other.left)
    .map(({ character }) => character)
    .join("");

test("Value that closes its isolate by a hidden character", async () => {
  // It closes the isolate that it is in, and then writes what follows from right to left.
  const given = "Atlas\u2069\u202E";
  const host = await sentence(words("Paid to: "), value(given), words(", 300 loans of 12"));

  expect({
    seen: seenInOneLine(host),
    unchanged: every("*", host).some((element) => element.textContent === given),
  }).toEqual({ seen: "Paidto:Atlas,300loansof12", unchanged: true });
});

const number = (text: string): TextPiece => ({ kind: "value", text, form: "number" });

/** The digits of a number that cannot be seen in a window: outside of it, or under something. */
const digitsOutOfSight = (host: HTMLElement, digits: string): string[] => {
  const node = textNodes(host).find((each) => each.textContent === digits);
  if (node === undefined) {
    return ["the number is not there"];
  }
  return charactersOf(digits).filter((_digit, at) => {
    const range = document.createRange();
    range.setStart(node, at);
    range.setEnd(node, at + 1);
    // Where the line wraps, an engine also gives an empty box, at the end of the line before.
    const box = [...range.getClientRects()].find((each) => each.width > 0);
    if (box === undefined) {
      return true;
    }
    const onTop = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
    return (
      box.left < -0.5 ||
      box.right > window.innerWidth + 0.5 ||
      node.parentElement?.contains(onTop) !== true
    );
  });
};

test("Number longer than its line", async () => {
  const digits = "115792089237316195423570985008687907853269984665640564039457584007913129639935";
  await page.viewport(320, 600);
  const lines = [{ kind: "sentence" as const, pieces: [words("Supply: "), number(digits)] }];
  const host = await inPage(() => h(TextBlock, { lines }), { width: "320px" });

  expect({ sideways: scrollsSideways(), unseen: digitsOutOfSight(host, digits) }).toEqual({
    sideways: false,
    unseen: [],
  });
});

test("Number that fits its line is not broken", async () => {
  const digits = "123456789012";
  await page.viewport(320, 900);
  // One sentence for each number of words before it, so that some leave it no room in their line.
  const lines = Array.from({ length: 24 }, (_line, index) => ({
    kind: "sentence" as const,
    pieces: [words("of ".repeat(index + 1)), number(digits)],
  }));
  const host = await inPage(() => h(TextBlock, { lines }), { width: "320px" });

  const numbers = every("p", host).map((line) => {
    const held = every("*", line).find((element) => element.textContent === digits) ?? line;
    return {
      lines: linesOf(held),
      under: held.getBoundingClientRect().top > line.getBoundingClientRect().top + 10,
    };
  });

  expect({
    broken: numbers.filter((each) => each.lines !== 1).length,
    someGoDown: numbers.some((each) => each.under),
  }).toEqual({ broken: 0, someGoDown: true });
});

/** Where a character of a text is drawn. */
const characterBox = (node: Node, at: number): DOMRect => {
  const range = document.createRange();
  range.setStart(node, at);
  range.setEnd(node, at + 1);
  return range.getBoundingClientRect();
};

/** The numbers whose comma is drawn in a line under them. */
const partedFromTheirMark = (host: HTMLElement): string[] => {
  const nodes = textNodes(host).filter((node) => (node.textContent ?? "") !== "");
  return nodes.flatMap((node, index) => {
    const before = nodes[index - 1];
    if (before === undefined || node.textContent?.startsWith(",") !== true) {
      return [];
    }
    const digit = characterBox(before, (before.textContent ?? "").length - 1);
    return characterBox(node, 0).top > digit.top + digit.height / 2
      ? [before.textContent ?? ""]
      : [];
  });
};

test("Mark after a number", async () => {
  const numbers = ["12", "1,234.50", "7", "\u22123", "250\u00A0000", "+48", "9\u2019600", "31"];
  const pieces = [...numbers, ...numbers, ...numbers].flatMap((each) => [
    number(each),
    words(", "),
  ]);
  await page.viewport(800, 900);
  const lines = [{ kind: "sentence" as const, pieces }];
  const host = await inPage(() => h(TextBlock, { lines }), { width: "320px" });

  const parted = new Set<string>();
  const heights = new Set<number>();
  for (let width = 200; width <= 320; width += 1) {
    host.style.setProperty("width", `${width}px`);
    for (const each of partedFromTheirMark(host)) {
      parted.add(each);
    }
    heights.add(host.offsetHeight);
  }

  expect({ parted: [...parted], wraps: Math.min(...heights) > 40 }).toEqual({
    parted: [],
    wraps: true,
  });
});
