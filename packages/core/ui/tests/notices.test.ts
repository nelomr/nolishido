// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";
import { h } from "vue";

import { AppNotice, TextBlock } from "../src/index.ts";
import {
  descriptionOf,
  drawnTexts,
  elementsByRole,
  markedTexts,
  nameOfGroup,
  readMarkup,
  rendered,
  textsOfRole,
} from "./rendered-markup.ts";

const noticeOf = async (props: Record<string, unknown>) =>
  readMarkup(await rendered(AppNotice, props));

const NAMED = "The branch “Bibliothèque” is closed today.";

/** The same sentence as an app draws it, with the name alone marked with its language. */
const withItsName = () => [
  "The branch “",
  h("bdi", { lang: "fr" }, "Bibliothèque"),
  "” is closed today.",
];

/** A notice of an app that draws the sentence of its text itself. */
const noticeOfSentence = async (props: Record<string, unknown>) =>
  readMarkup(await rendered({ render: () => h(AppNotice, props, { text: withItsName }) }));

test("Notice that comes later", async () => {
  const text = "The catalogue could not be read.";

  const before = await noticeOf({ tone: "neutral" });
  const after = await noticeOf({ tone: "error", text });

  expect({
    before: {
      alert: textsOfRole(before, "alert"),
      status: textsOfRole(before, "status"),
      boxes: elementsByRole(before, "group").length,
    },
    after: { alert: textsOfRole(after, "alert"), status: textsOfRole(after, "status") },
  }).toEqual({
    before: { alert: [""], status: [""], boxes: 0 },
    after: { alert: [text], status: [""] },
  });
});

test("Notice of what is awaited", async () => {
  const title = "Looking for the book";
  const text = "The catalogue has not answered yet.";

  const root = await noticeOf({ tone: "neutral", title, text });
  const watched = await noticeOf({ tone: "warning", title, text });

  const awaitedIn = (notice: typeof root) =>
    elementsByRole(notice, "status").map((place) => drawnTexts(place).map((drawn) => drawn.text));

  expect({
    status: awaitedIn(root),
    alert: textsOfRole(root, "alert"),
    watched: { status: awaitedIn(watched), alert: textsOfRole(watched, "alert") },
    boxes: elementsByRole(root, "group").map((box) => ({
      name: nameOfGroup(root, box),
      description: descriptionOf(root, box),
    })),
  }).toEqual({
    status: [[title, text]],
    alert: [""],
    watched: { status: [[title, text]], alert: [""] },
    boxes: [{ name: title, description: text }],
  });
});

test("Name in another language inside the text of a notice", async () => {
  const alone = await noticeOfSentence({ tone: "error", text: NAMED });
  const titled = await noticeOfSentence({ tone: "neutral", title: "Loans", text: NAMED });

  const boxesIn = (notice: typeof alone) =>
    elementsByRole(notice, "group").map((box) => ({
      name: nameOfGroup(notice, box),
      description: descriptionOf(notice, box),
    }));

  expect({
    alone: {
      announced: textsOfRole(alone, "alert"),
      boxes: boxesIn(alone),
      marked: markedTexts(alone),
    },
    titled: { boxes: boxesIn(titled), marked: markedTexts(titled) },
  }).toEqual({
    alone: {
      announced: [NAMED],
      boxes: [{ name: NAMED, description: "" }],
      marked: [{ lang: "fr", text: "Bibliothèque" }],
    },
    titled: {
      boxes: [{ name: "Loans", description: NAMED }],
      marked: [{ lang: "fr", text: "Bibliothèque" }],
    },
  });
});

test("Sentence of the app for a text that is not there", async () => {
  const silent = await noticeOfSentence({ tone: "neutral" });
  const titled = await noticeOfSentence({ tone: "neutral", title: "Loans" });

  expect({
    silent: {
      alert: textsOfRole(silent, "alert"),
      status: textsOfRole(silent, "status"),
      boxes: elementsByRole(silent, "group").length,
    },
    titled: {
      status: textsOfRole(titled, "status"),
      descriptions: elementsByRole(titled, "group").map((box) => descriptionOf(titled, box)),
    },
  }).toEqual({
    silent: { alert: [""], status: [""], boxes: 0 },
    titled: { status: ["Loans"], descriptions: [""] },
  });
});

const OVER = "3 books are over your limit";

/** A block of text with one sentence, as an app puts it inside a notice. */
const blockInside = () =>
  h(TextBlock, {
    lines: [
      {
        kind: "sentence",
        pieces: [
          { kind: "value", text: "3", form: "number" },
          { kind: "words", text: " books are over your limit" },
        ],
      },
    ],
  });

const noticeHolding = async (props: Record<string, unknown>) =>
  readMarkup(await rendered({ render: () => h(AppNotice, props, { default: blockInside }) }));

// Where two elements meet, the markup has no space between their texts and a browser reads one.
const unspaced = (read: string): string => read.replaceAll(" ", "");

/** What each place for the status says, in the order in which it is read. */
const readInStatus = (notice: Awaited<ReturnType<typeof noticeHolding>>) =>
  textsOfRole(notice, "status").map(unspaced);

test("Part inside a notice", async () => {
  const title = "Stopped by your limit";

  const notice = await noticeHolding({ tone: "warning", title });

  expect({
    status: readInStatus(notice),
    alert: textsOfRole(notice, "alert"),
    boxes: elementsByRole(notice, "group").map((box) => ({
      name: nameOfGroup(notice, box),
      description: descriptionOf(notice, box),
    })),
  }).toEqual({
    status: [unspaced(`${title} ${OVER}`)],
    alert: [""],
    boxes: [{ name: title, description: OVER }],
  });
});

test("Notice with a part and no words", async () => {
  const notice = await noticeHolding({ tone: "neutral" });

  expect({
    status: readInStatus(notice),
    alert: textsOfRole(notice, "alert"),
    names: elementsByRole(notice, "group").map((box) => nameOfGroup(notice, box)),
  }).toEqual({
    status: [unspaced(OVER)],
    alert: [""],
    names: [OVER],
  });
});

test("Part after the words of a notice", async () => {
  const title = "Stopped by your limit";
  const text = "The loan was not made.";

  const titled = await noticeHolding({ tone: "warning", title, text });
  const untitled = await noticeHolding({ tone: "warning", text });

  const boxesIn = (notice: typeof titled) =>
    elementsByRole(notice, "group").map((box) => ({
      name: nameOfGroup(notice, box),
      description: unspaced(descriptionOf(notice, box)),
    }));

  expect({
    status: readInStatus(titled),
    titled: boxesIn(titled),
    untitled: boxesIn(untitled),
  }).toEqual({
    status: [unspaced(`${title} ${text} ${OVER}`)],
    titled: [{ name: title, description: unspaced(`${text} ${OVER}`) }],
    untitled: [{ name: text, description: unspaced(OVER) }],
  });
});
