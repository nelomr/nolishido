// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { AppNotice } from "../src/index.ts";
import {
  descriptionOf,
  drawnTexts,
  elementsByRole,
  nameOfGroup,
  readMarkup,
  rendered,
  textsOfRole,
} from "./rendered-markup.ts";

const noticeOf = async (props: Record<string, unknown>) =>
  readMarkup(await rendered(AppNotice, props));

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
