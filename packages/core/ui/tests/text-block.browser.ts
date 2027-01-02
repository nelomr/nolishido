// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The lines of a block of text, as a browser shows them.
import { beforeAll, expect, test } from "vite-plus/test";
import { page } from "vite-plus/test/browser";
import { h } from "vue";

import { TextBlock, type TextLine, type TextPiece } from "../src/index.ts";
import { EACH_ISOLATE_CUT } from "./each-isolate-cut.ts";
import {
  appStyleFirst,
  drawn,
  every,
  inPage,
  linesOf,
  scrollsSideways,
  usePage,
} from "./in-page.ts";
import { loadPackageFonts } from "./package-fonts.ts";
import { cutBoxOf, MARKS, piled, withoutMarks } from "./piled-marks.ts";
import { linesWritten, rightSidesOf } from "./written-lines.ts";

usePage();

beforeAll(loadPackageFonts);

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

/** What `look` finds as the package is, and then in an app that makes each isolate a box that is cut. */
const inBothWays = <Found>(look: () => Found): { asItIs: Found; cut: Found } => {
  const asItIs = look();
  appStyleFirst(EACH_ISOLATE_CUT);
  return { asItIs, cut: look() };
};

/** What `look` finds at any width from 150 to 600 px, once each. */
const atEachWidth = (host: HTMLElement, look: () => readonly string[]): string[] => {
  const found = new Set<string>();
  for (let width = 150; width <= 600; width += 1) {
    host.style.setProperty("width", `${width}px`);
    for (const each of look()) {
      found.add(each);
    }
  }
  return [...found];
};

/** A character that is seen, and where it is in the page. */
interface Place {
  readonly character: string;
  readonly range: Range;
}

/** Each character that is seen, in the order in which it is read. */
const placesIn = (root: Node): Place[] =>
  textNodes(root).flatMap((node) =>
    charactersOf(node.textContent ?? "").flatMap((character, at) => {
      if (character.trim() === "") {
        return [];
      }
      const range = document.createRange();
      range.setStart(node, at);
      range.setEnd(node, at + 1);
      return [{ character, range }];
    }),
  );

/** Where the line wraps, an engine also gives an empty box, at the end of the line before. */
const boxAt = (place: Place | undefined): DOMRect | undefined =>
  [...(place?.range.getClientRects() ?? [])].find(({ width }) => width > 0);

const inOneLine = (one: Place | undefined, other: Place | undefined): boolean => {
  const [box, next] = [boxAt(one), boxAt(other)];
  return box !== undefined && next !== undefined && Math.abs(box.top - next.top) < box.height / 2;
};

/** The signs of these sentences that close or end, and those that open. */
const [CLOSES, OPENS] = [",.:;)”", "(“"];

/** A sign and the character that it has to be in one line with, in the order in which they are read. */
interface Pair {
  readonly one: Place | undefined;
  readonly other: Place | undefined;
  /** What is wrong when they are in two lines. */
  readonly says: string;
}

/**
 * Finds the signs that begin a line and should not, and those that end one. What is beside each sign
 * is looked for once, so that each width only asks where the signs and their neighbours are.
 */
const signsAloneIn = (host: HTMLElement): (() => string[]) => {
  const places = placesIn(host);
  const pairs = places.flatMap((place, index): Pair[] => {
    const { character } = place;
    if (CLOSES.includes(character)) {
      return [{ one: places[index - 1], other: place, says: `${character} begins a line` }];
    }
    return OPENS.includes(character)
      ? [{ one: place, other: places[index + 1], says: `${character} ends a line` }]
      : [];
  });
  return () => pairs.filter(({ one, other }) => !inOneLine(one, other)).map(({ says }) => says);
};

const wider = (host: HTMLElement): string[] =>
  host.scrollWidth > host.clientWidth ? ["wider than its place"] : [];

test("Comma after a value, at every width", async () => {
  const host = await sentence(
    words("The atlas is at "),
    value("Harbour"),
    words(", with "),
    number("12 books"),
    words(", and the desk has "),
    number("300"),
    words("; ask for it at the next branch ("),
    value("North gate"),
    words(")."),
  );

  const signsAlone = signsAloneIn(host);

  expect(inBothWays(() => atEachWidth(host, () => [...signsAlone(), ...wider(host)]))).toEqual({
    asItIs: [],
    cut: [],
  });
});

/** What holds a value with the signs next to it: the isolate around the one text that it is. */
const heldWith = (host: HTMLElement, text: string): string | undefined =>
  textNodes(host)
    .find((node) => node.textContent === text)
    ?.parentElement?.closest("bdi")?.textContent;

/** It takes three lines or more in a place of 600 px. */
const LONG_NAME =
  "A journey around the world told day by day with the trains and the ships that the travellers " +
  "took and the places where they had to wait and the money that was spent on the way and the bet " +
  "that they had made before they left the city";

test("Bracket and quote before a value, at every width", async () => {
  const host = await sentence(
    words("The desk lent "),
    number("12 books"),
    words(" ("),
    number("300"),
    words(") from the shelf “"),
    value("North gate"),
    words("” and found one (“"),
    value(LONG_NAME),
    words("”), which is here."),
  );

  const alone = inBothWays(() => atEachWidth(host, signsAloneIn(host)));

  expect({ alone, held: ["12 books", "300"].map((text) => heldWith(host, text)) }).toEqual({
    alone: { asItIs: [], cut: [] },
    held: ["12 books", "(300)"],
  });
});

test("Comma after a value of several lines", async () => {
  appStyleFirst(EACH_ISOLATE_CUT);
  const host = await sentence(words("The desk found "), value(LONG_NAME), words(", and kept it."));
  const places = placesIn(host);
  const at = places.findIndex(({ character }) => character === ",");
  const [last, comma] = [places[at - 1], places[at]];

  expect({
    severalLines: linesOf(every("bdi", host)[0] ?? host) >= 3,
    afterTheLastWord: inOneLine(last, comma),
    apart: Math.round((boxAt(comma)?.left ?? Number.NaN) - (boxAt(last)?.right ?? Number.NaN)),
  }).toEqual({ severalLines: true, afterTheLastWord: true, apart: 0 });
});

const linesIn = (node: Node): DOMRect[] => {
  const range = document.createRange();
  range.selectNodeContents(node);
  return [...range.getClientRects()].filter(({ width }) => width > 0);
};

/** Two texts side by side in a line can share this much, in px: an engine rounds each by itself. */
const A_PART = 0.5;

/**
 * The box that is cut around the text with marks, and how far they can go, in px, into the lines of
 * the texts out of it.
 */
const marksIn = (host: HTMLElement): { readonly heldBy: string; readonly into: number } => {
  const nodes = textNodes(host);
  const marked = nodes.find((node) => node.textContent?.includes(MARKS) === true);
  const box = cutBoxOf(marked?.parentElement ?? null);
  const { top, bottom } = box?.getBoundingClientRect() ?? { top: -Infinity, bottom: Infinity };
  const columns = marked === undefined ? [] : linesIn(marked);
  const depths = nodes
    .filter((node) => box?.contains(node) !== true && node !== marked)
    .flatMap(linesIn)
    .filter((line) =>
      columns.some(
        ({ left, right }) => Math.min(right, line.right) - Math.max(left, line.left) > A_PART,
      ),
    )
    .map((line) => Math.min(bottom, line.bottom) - Math.max(top, line.top));
  return {
    heldBy: withoutMarks(box?.textContent ?? "nothing"),
    into: Math.round(Math.max(0, ...depths) * 10) / 10,
  };
};

/** Takes one line at 600 px and several at 120. */
const PILED_WIDTHS = [600, 120];

test("Marks piled on the letters of a value", async () => {
  appStyleFirst(EACH_ISOLATE_CUT);
  await page.viewport(800, 900);
  const [before, name, after] = [
    "The desk has looked for the book on every shelf of the library and it was found at last",
    "Atlas of the coast",
    "so a reader who comes before the end of the day can take it home from any of the branches",
  ];
  const under = [words("The next one is looked for tomorrow, and a letter says so to who waits.")];
  const drawnWith = async (opens: string, closes: string) => {
    const pieces = [words(`${before} ${opens}`), value(piled(name)), words(`${closes} ${after}`)];
    const lines = [pieces, under].map((each) => ({ kind: "sentence" as const, pieces: each }));
    const host = await inPage(() => h(TextBlock, { lines }));
    return PILED_WIDTHS.map((width) => {
      host.style.setProperty("width", `${width}px`);
      return marksIn(host);
    });
  };

  const withNoSigns = await drawnWith("", "");

  expect(await drawnWith("(", "),")).toEqual(
    withNoSigns.map(({ into }) => ({ heldBy: `(${name}),`, into })),
  );
});

test("What follows is not a sign", async () => {
  const followed = [
    ["12", "%"],
    ["12", " books"],
    ["12", "th"],
    ["12", "’s"],
    ["12", "'s"],
    ["12", ".50 each"],
    ["10", ":30"],
    ["library", ".example.com"],
  ] as const;
  await page.viewport(800, 600);
  const lines = followed.map(([shown, after]) => ({
    kind: "sentence" as const,
    pieces: [words("At the desk: "), value(shown), words(after)],
  }));
  const host = await inPage(() => h(TextBlock, { lines }), { width: "600px" });

  expect(
    every("p", host).map((each) => ({
      reads: each.innerText,
      held: every("bdi", each).map(({ textContent }) => textContent),
    })),
  ).toEqual(
    followed.map(([shown, after]) => ({ reads: `At the desk: ${shown}${after}`, held: [shown] })),
  );
});

test("Signs in a line from right to left", async () => {
  const [before, after] = ["الكتب في", "مفتوحة اليوم"];
  const name = "Harbour";
  const host = await sentence(words(`${before} (`), value(name), words(`)، ${after}`));
  const parts = [before, "(", name, ")", "،", after];

  expect(
    inBothWays(() => ({ across: fromTheLeft(host, parts), lines: linesUsed(host, parts) })),
  ).toEqual({
    asItIs: { across: parts.toReversed(), lines: 1 },
    cut: { across: parts.toReversed(), lines: 1 },
  });
});

test("Values with no sign, and in their line", async () => {
  // Its first word has room after the words before it at every width.
  const before = "It is ";
  const host = await sentence(words(before), value(LONG_NAME), words(", at "), value("Harbour"));
  const places = placesIn(host);
  const first = before.replaceAll(" ", "").length;
  const begins = atEachWidth(host, () =>
    inOneLine(places[first - 1], places[first]) ? [] : ["under the words before it"],
  );

  const [long, plain] = every("bdi", host);
  expect({
    begins,
    severalLines: linesOf(long ?? host) >= 3,
    textsOfTheOneWithNoSign: plain?.childNodes.length,
  }).toEqual({ begins: [], severalLines: true, textsOfTheOneWithNoSign: 1 });
});

test("Bigger sentences", async () => {
  appStyleFirst(".bigger { --text-block-sentence-size: var(--text-xl); }");
  await page.viewport(800, 600);
  const lines = [
    { kind: "sentence" as const, pieces: [words("Books on loan: "), value("12")] },
    { kind: "item" as const, pieces: [words("Atlases: "), value("3")] },
    { kind: "note" as const, text: "Only the first shelves are listed." },
  ];
  const host = await inPage(() => [
    h(TextBlock, { lines, class: "bigger" }),
    h(TextBlock, { lines }),
  ]);

  const sizes = every("p, li", host).map((each) => getComputedStyle(each).fontSize);

  // Of each block, its sentence, its item and its note; the first block is the one of the bigger size.
  expect(sizes).toEqual(["23px", "16px", "14px", "19px", "16px", "14px"]);
});

/** The lines that break a code somewhere other than after a low line. */
const endingOtherwise = (lines: readonly string[]): string[] =>
  lines.slice(0, -1).filter((line) => !line.endsWith("_"));

const CODE = "RETURN_TO_ANOTHER_BRANCH_PENDING";

test("Code that fits in a line", async () => {
  const code = "RETURN_TO_BRANCH";
  const host = await sentence(words("The desk has marked the loan as "), value(code));
  const held = every("bdi", host)[0] ?? host;
  const written = held.getBoundingClientRect();
  const before = written.left - host.getBoundingClientRect().left;

  // Room after the words for a part of the code, and not for all of it.
  const width = Math.ceil(before + written.width * 0.75);
  host.style.setProperty("width", `${width}px`);
  const [first] = placesIn(host);
  const [start] = placesIn(held);

  expect({
    fitsInALine: written.width <= width,
    lines: linesWritten(held),
    underTheWords: !inOneLine(first, start),
  }).toEqual({ fitsInALine: true, lines: [code], underTheWords: true });
});

test("Code that does not fit in a line", async () => {
  await page.viewport(320, 600);
  const lines = [{ kind: "sentence" as const, pieces: [words("Marked as "), value(CODE)] }];
  const host = await inPage(() => h(TextBlock, { lines }), { width: "288px" });
  const held = every("bdi", host)[0] ?? host;
  const written = linesWritten(held);

  expect({
    severalLines: written.length > 1,
    endingOtherwise: endingOtherwise(written),
    reads: host.innerText.trim(),
    holds: held.textContent,
    outside: wider(host),
    sideways: scrollsSideways(),
  }).toEqual({
    severalLines: true,
    endingOtherwise: [],
    reads: `Marked as ${CODE}`,
    holds: CODE,
    outside: [],
    sideways: false,
  });
});

test("Code of several lines in a sentence, from right to left", async () => {
  const before = "حالة هذه الإعارة:";
  await page.viewport(320, 600);
  const lines = [{ kind: "sentence" as const, pieces: [words(`${before} `), value(CODE)] }];
  const host = await inPage(() => h(TextBlock, { lines }), { width: "288px", direction: "rtl" });
  const side = boxOf(host, before)?.right ?? Number.NaN;
  const sides = rightSidesOf(every("bdi", host)[0] ?? host);

  expect({
    severalLines: sides.length > 1,
    awayFromTheSide: sides.map((right) => Math.round(side - right)).filter((away) => away !== 0),
  }).toEqual({ severalLines: true, awayFromTheSide: [] });
});

test("Code with signs beside it", async () => {
  // The second one ends with a low line, so nothing but its sign follows that low line.
  const codes = [CODE, `${CODE}_`];
  await page.viewport(800, 600);
  const lines = codes.map((code) => ({
    kind: "sentence" as const,
    pieces: [
      words("The desk marked the loan ("),
      value(code),
      words("), and wrote to the reader."),
    ],
  }));
  const host = await inPage(() => h(TextBlock, { lines }), { width: "600px" });
  const held = every("bdi", host);
  const signsAlone = signsAloneIn(host);

  const found = inBothWays(() => {
    const signs = atEachWidth(host, () => [...signsAlone(), ...wider(host)]);
    host.style.setProperty("width", "288px");
    const codesRead = held.map((each) => {
      const written = linesWritten(each);
      return {
        severalLines: written.length > 1,
        endingOtherwise: endingOtherwise(written),
        holds: each.textContent,
      };
    });
    return { signs, codesRead };
  });

  const kept = {
    signs: [],
    codesRead: codes.map((code) => ({
      severalLines: true,
      endingOtherwise: [],
      holds: `(${code}),`,
    })),
  };
  expect(found).toEqual({ asItIs: kept, cut: kept });
});

test("Code with a part longer than its line", async () => {
  const code = `SHELF_${"ABCDEFGHIJ".repeat(5)}`;
  await page.viewport(320, 600);
  const lines = [{ kind: "sentence" as const, pieces: [words("Marked as "), value(code)] }];
  const host = await inPage(() => h(TextBlock, { lines }), { width: "288px" });

  expect({
    reads: host.innerText.trim(),
    outside: wider(host),
    sideways: scrollsSideways(),
  }).toEqual({ reads: `Marked as ${code}`, outside: [], sideways: false });
});

test("Value that is no code", async () => {
  // One word with no low line, and several words with them; both longer than a line.
  const values = [
    "RETURNTOANOTHERBRANCHPENDING",
    "RETURN_TO_BRANCH or RENEW_BY_POST or ASK_AT_THE_DESK",
  ];
  await page.viewport(320, 600);
  const lines = values.map((each) => ({
    kind: "sentence" as const,
    pieces: [words("Marked as "), value(each)],
  }));
  const host = await inPage(() => h(TextBlock, { lines }), { width: "288px" });

  // A box of its own has one rectangle; a value in its line has one for each line.
  expect(
    every("bdi", host).map((held) => ({
      texts: held.childNodes.length,
      inItsLine: held.getClientRects().length > 1,
    })),
  ).toEqual(values.map(() => ({ texts: 1, inItsLine: true })));
});

test("Word with low lines of more than 200 characters", async () => {
  const longest = "BAY_".repeat(50);
  await page.viewport(320, 900);
  const lines = [longest, `${longest}S`].map((each) => ({
    kind: "sentence" as const,
    pieces: [words("Marked as "), value(each)],
  }));
  const host = await inPage(() => h(TextBlock, { lines }), { width: "288px" });

  // A line can break between two texts of a code. The low line that ends it has nothing after it.
  expect(
    every("bdi", host).map((held) => ({
      characters: held.textContent.length,
      texts: textNodes(held).filter(({ textContent }) => textContent !== "").length,
      inItsLine: held.getClientRects().length > 1,
    })),
  ).toEqual([
    { characters: 200, texts: 50, inItsLine: false },
    { characters: 201, texts: 1, inItsLine: true },
  ]);
});

test("Number with low lines in a sentence", async () => {
  const given = "1_200_books_on_loan";
  await page.viewport(320, 600);
  const lines = [{ kind: "sentence" as const, pieces: [words("Today: "), number(given)] }];
  const host = await inPage(() => h(TextBlock, { lines }), { width: "120px" });
  const held = every("bdi", host)[0] ?? host;
  const places = placesIn(held);
  const end = host.getBoundingClientRect().right;

  // What begins a line had no room in the line before it.
  const beforeTheEnd = places.slice(1).flatMap((place, index) => {
    const last = places[index];
    const room = end - (boxAt(last)?.right ?? Number.NaN);
    const isFull = (boxAt(place)?.width ?? Number.NaN) > room - 0.5;
    return inOneLine(last, place) || isFull ? [] : [`${last?.character} / ${place.character}`];
  });

  expect({
    texts: held.childNodes.length,
    severalLines: linesWritten(held).length > 1,
    beforeTheEnd,
  }).toEqual({ texts: 1, severalLines: true, beforeTheEnd: [] });
});

/** A title of a catalogue of several lines, the longest that a row of a list has. */
const LONG_TITLE =
  "The garden at the end of the long road, with the letters that the two sisters wrote to each " +
  "other during the winter and that nobody had read until the house was sold, now in one volume " +
  "with the drawings of the first edition, the map of the garden and the list of its trees";

/** It has no space where a line could break. */
const LONG_MARK = `${"a1".repeat(37)}b`;

const ARABIC_TITLE =
  "الحديقة في آخر الطريق الطويل، مع الرسائل التي كتبتها الأختان إحداهما إلى الأخرى خلال الشتاء " +
  "ولم يقرأها أحد حتى بيع البيت، في مجلد واحد مع رسوم الطبعة الأولى وخريطة الحديقة وقائمة أشجارها";

const item = (...pieces: readonly TextPiece[]) => ({ kind: "item" as const, pieces });

const THREE_ROWS = [
  item(words(`${LONG_TITLE}: `), number("2")),
  item(words("Shelf mark: "), value(LONG_MARK)),
  item(words("Dune: "), number("12")),
];

const pixels = (length: string): number => Number.parseFloat(length);

const emPixels = (): number => pixels(getComputedStyle(document.documentElement).fontSize);

/** Each line of the words of an element, from the first: its two sides and the height of its middle. */
const wordLines = (element: Element): { left: number; right: number; middle: number }[] => {
  const boxes = textNodes(element).flatMap(linesIn);
  const lines: DOMRect[][] = [];
  for (const box of boxes.toSorted((one, other) => one.top - other.top)) {
    const line = lines.at(-1);
    const [first] = line ?? [];
    if (first !== undefined && box.top - first.top < first.height / 2) {
      line?.push(box);
    } else {
      lines.push([box]);
    }
  }
  return lines.map((line) => ({
    left: Math.min(...line.map(({ left }) => left)),
    right: Math.max(...line.map(({ right }) => right)),
    middle: line.reduce((sum, { top, bottom }) => sum + (top + bottom) / 2, 0) / line.length,
  }));
};

/** The box of the mark of a row, which is its own `::before`, placed against the row. */
const markOf = (row: HTMLElement): DOMRect | undefined => {
  const mark = getComputedStyle(row, "::before");
  const isPlaced = mark.position === "absolute" && getComputedStyle(row).position === "relative";
  if (mark.content === "none" || !isPlaced) {
    return undefined;
  }
  const box = row.getBoundingClientRect();
  return new DOMRect(
    box.left + pixels(mark.left) + pixels(mark.marginLeft),
    box.top + pixels(mark.top) + pixels(mark.marginTop),
    pixels(mark.width),
    pixels(mark.height),
  );
};

/** How light a colour written as `rgb()` is. */
const lightness = (colour: string): number => {
  const [red = 0, green = 0, blue = 0] = colour.match(/[\d.]+/g)?.map(Number) ?? [];
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
};

/** The diameter of a mark that is a circle, to the pixel. */
const dotOf = (shape: string): number | undefined => {
  const radius = /^circle\(([\d.]+)px/.exec(shape)?.[1];
  return radius === undefined ? undefined : Math.round(2 * Number(radius));
};

/** A row and its mark, both measured from the side of the list where the lines of the row begin. */
const markedRow = (row: HTMLElement) => {
  const rightToLeft = getComputedStyle(row).direction === "rtl";
  const box = (row.closest("ul") ?? row).getBoundingClientRect();
  const fromItsSide = (left: number, right: number): number =>
    Math.round(rightToLeft ? box.right - right : left - box.left);
  const lines = wordLines(row);
  const mark = markOf(row);
  const drawnAs = getComputedStyle(row, "::before");
  return {
    rightToLeft,
    severalLines: lines.length >= 2,
    wordsBeginAt: [...new Set(lines.map(({ left, right }) => fromItsSide(left, right)))],
    markBeginsAt: mark === undefined ? "no mark" : fromItsSide(mark.left, mark.right),
    markByTheFirstLine:
      Math.abs((mark?.top ?? Number.NaN) + (mark?.height ?? 0) / 2 - (lines[0]?.middle ?? 0)) <= 2,
    dot: dotOf(drawnAs.clipPath),
    lighterThanTheWords:
      lightness(drawnAs.backgroundColor) > lightness(getComputedStyle(row).color),
  };
};

test("Row of two lines", async () => {
  await page.viewport(800, 900);
  const lines = [item(words(LONG_TITLE)), item(words(ARABIC_TITLE))];
  const host = await inPage(() => h(TextBlock, { lines }), { width: "480px" });

  const marked = {
    severalLines: true,
    wordsBeginAt: [16],
    markBeginsAt: 0,
    markByTheFirstLine: true,
    dot: 5,
    lighterThanTheWords: true,
  };
  expect(every("li", host).map(markedRow)).toEqual([
    { rightToLeft: false, ...marked },
    { rightToLeft: true, ...marked },
  ]);
});

/** Where each row is: its column and its place from the top, both counted from 0. */
const placesOf = (rows: readonly HTMLElement[]): (readonly [column: number, line: number])[] => {
  const boxes = rows.map((row) => row.getBoundingClientRect());
  const inOrder = (values: number[]) => [...new Set(values)].toSorted((one, other) => one - other);
  const lefts = inOrder(boxes.map(({ left }) => Math.round(left)));
  const tops = inOrder(boxes.map(({ top }) => Math.round(top)));
  return boxes.map(({ left, top }) => [
    lefts.indexOf(Math.round(left)),
    tops.indexOf(Math.round(top)),
  ]);
};

const columnsOf = (host: HTMLElement): number =>
  new Set(every("li", host).map((row) => Math.round(row.getBoundingClientRect().left))).size;

/** Six rows of 20 characters, their values included. */
const SIX_SHORT = [
  item(words("Copies of Dune: "), number("1284")),
  item(words("Loans this week: "), number("112")),
  item(words("Atlases on loan: "), number("305")),
  item(words("Maps at the desk: "), number("17")),
  item(words("Globes returned: "), number("268")),
  item(words("Books of the sea: "), number("42")),
];

const listOf = (lines: readonly TextLine[], width: string) =>
  inPage(() => h(TextBlock, { lines }), { width });

test("Six short rows", async () => {
  await page.viewport(800, 900);
  const wide = await listOf(SIX_SHORT, "30rem");
  const narrow = await listOf(SIX_SHORT, "20rem");
  const [first, second, , fourth] = every("li", wide).map((row) => row.getBoundingClientRect());

  expect({
    wide: placesOf(every("li", wide)),
    narrow: placesOf(every("li", narrow)),
    // Two columns of 13rem with 12px between them, and 30.4px from a row to the next.
    secondColumnAt: Math.round((fourth?.left ?? Number.NaN) - (first?.left ?? Number.NaN)),
    rowsApartAsDrawn:
      Math.abs((second?.top ?? Number.NaN) - (first?.top ?? Number.NaN) - 30.4) <= 1,
  }).toEqual({
    wide: [
      [0, 0],
      [0, 1],
      [0, 2],
      [1, 0],
      [1, 1],
      [1, 2],
    ],
    narrow: SIX_SHORT.map((_row, line) => [0, line]),
    secondColumnAt: 220,
    rowsApartAsDrawn: true,
  });
});

test("Row that is longer, and five rows", async () => {
  await page.viewport(800, 900);
  // One of the six has 21 characters.
  const longer = SIX_SHORT.with(3, item(words("Maps at the desk: "), number("170")));

  expect({
    longer: columnsOf(await listOf(longer, "30rem")),
    five: columnsOf(await listOf(SIX_SHORT.slice(0, 5), "30rem")),
    sixOf20: columnsOf(await listOf(SIX_SHORT, "30rem")),
  }).toEqual({ longer: 1, five: 1, sixOf20: 2 });
});

/** Where a note under a list is, and the list that follows it. */
const noteAndNext = (host: HTMLElement) => {
  const [list, next] = every("ul", host);
  const note = every("p", host)[0] ?? host;
  const rows = every("li", list);
  const box = note.getBoundingClientRect();
  const style = getComputedStyle(note);
  const wordsLeft = (element: Element) => wordLines(element)[0]?.left ?? Number.NaN;
  const lastRowEnds = Math.max(
    ...rows.map(
      (row) => row.getBoundingClientRect().bottom - pixels(getComputedStyle(row).paddingBottom),
    ),
  );
  return {
    fromTheWordsOfTheRows: Math.round(wordsLeft(note) - wordsLeft(rows[0] ?? host)),
    underTheLastRow: Math.round(box.top + pixels(style.paddingTop) - lastRowEnds),
    overTheNextList: Math.round(
      (next?.getBoundingClientRect().top ?? Number.NaN) -
        (box.bottom - pixels(style.paddingBottom)),
    ),
  };
};

test("Two lists, the first with a note", async () => {
  await page.viewport(800, 900);
  const note = { kind: "note" as const, text: "The first 10 of the 12 received" };
  const after = [item(words("Ulysses: "), number("1"))];
  const ten = Array.from({ length: 10 }, (_row, index) =>
    item(words("Book "), number(String(index + 1))),
  );

  const ofLongRows = await listOf([...THREE_ROWS, note, ...after], "30rem");
  const ofColumns = await listOf([...ten, note, ...after], "30rem");

  const kept = { fromTheWordsOfTheRows: 0, underTheLastRow: 8, overTheNextList: 24 };
  expect({ ofLongRows: noteAndNext(ofLongRows), ofColumns: noteAndNext(ofColumns) }).toEqual({
    ofLongRows: kept,
    ofColumns: kept,
  });
});

test("List for a screen reader", async () => {
  await page.viewport(800, 900);
  const host = await inPage(() => h(TextBlock, { lines: THREE_ROWS }), { width: "480px" });
  const list = every("ul", host)[0] ?? host;

  await expect.element(list).toHaveRole("list");
  expect({
    // With no mark of the browser, WebKit takes the list as one only when it says so.
    role: list.getAttribute("role"),
    items: [...list.children].map((row) => [row.tagName, row.getAttribute("role")]),
    ofTheBrowser: every("li", list).map((row) => getComputedStyle(row).listStyleType),
    // The mark has no text, or one that is said to be empty.
    markReads: every("li", list).map((row) =>
      /^""(?: \/ "")?$/.test(getComputedStyle(row, "::before").content),
    ),
  }).toEqual({
    role: "list",
    items: THREE_ROWS.map(() => ["LI", null]),
    ofTheBrowser: THREE_ROWS.map(() => "none"),
    markReads: THREE_ROWS.map(() => true),
  });
});

const APP_SHAPE = "polygon(50% 0%, 100% 50%, 50% 100%, 0% 50%)";

/** What of a list grows with its text, and the shape of the mark of each row. */
const appMarks = (host: HTMLElement) =>
  every("li", host).map((row) => {
    const mark = getComputedStyle(row, "::before");
    const words = wordLines(row)[0]?.left ?? Number.NaN;
    return {
      shape: mark.clipPath,
      image: mark.backgroundImage,
      mark: [markOf(row)?.width, markOf(row)?.height],
      wordsIn: Math.round(words - host.getBoundingClientRect().left),
    };
  });

/** A policy of the page that refuses every `style` attribute. A page cannot take a policy back. */
const refuseInlineStyles = (): void => {
  const policy = document.createElement("meta");
  policy.httpEquiv = "Content-Security-Policy";
  policy.content = "style-src-attr 'none'";
  document.head.append(policy);
};

test("Mark of an app", async () => {
  await page.viewport(800, 900);
  appStyleFirst(
    `:root { --list-mark-clip: ${APP_SHAPE}; --list-mark-size: 0.75rem; --list-indent: 1.5rem; }`,
  );
  refuseInlineStyles();
  const refused: string[] = [];
  const note = ({ violatedDirective }: SecurityPolicyViolationEvent) =>
    refused.push(violatedDirective);
  document.addEventListener("securitypolicyviolation", note);

  const host = await inPage(() => h(TextBlock, { lines: THREE_ROWS }), { width: "480px" });
  const atFirst = { em: emPixels(), rows: appMarks(host) };
  appStyleFirst(":root { font-size: 200%; }");
  await drawn();
  const bigger = { em: emPixels(), rows: appMarks(host) };
  document.removeEventListener("securitypolicyviolation", note);

  const shaped = (mark: number, wordsIn: number) =>
    THREE_ROWS.map(() => ({ shape: APP_SHAPE, image: "none", mark: [mark, mark], wordsIn }));
  expect({ atFirst, bigger, refused }).toEqual({
    atFirst: { em: 16, rows: shaped(12, 24) },
    bigger: { em: 32, rows: shaped(24, 48) },
    refused: [],
  });
});
