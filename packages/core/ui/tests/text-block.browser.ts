// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The lines of a block of text, as a browser shows them.
import { expect, test } from "vite-plus/test";
import { page } from "vite-plus/test/browser";
import { h } from "vue";

import { TextBlock, type TextPiece } from "../src/index.ts";
import { every, inPage, usePage } from "./in-page.ts";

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
