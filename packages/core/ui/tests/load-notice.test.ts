// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import LoadNoticeView from "../src/molecules/load-notice-view.vue";
import { elementsIn, nameOfButton, readMarkup, rendered, textsOfRole } from "./rendered-markup.ts";

const MESSAGE = "The list could not be read.";

/** What the notice says in each place, and its buttons: whether each can be used and where it is. */
const noticeOf = async (load: { loading: boolean; failed: boolean; slow: boolean }) => {
  const texts = { loading: "Loading…", retry: "Try again" };
  const root = readMarkup(await rendered(LoadNoticeView, { ...load, message: MESSAGE, texts }));
  const elements = elementsIn(root);
  const lastPlace = elements.findLastIndex(({ attributes }) =>
    ["alert", "status"].includes(attributes.get("role") ?? ""),
  );
  return {
    status: textsOfRole(root, "status"),
    alert: textsOfRole(root, "alert"),
    buttons: elements
      .filter(({ tag }) => tag === "button")
      .map((button) => ({
        name: nameOfButton(root, button),
        enabled: !button.attributes.has("disabled"),
        afterThePlaces: elements.indexOf(button) > lastPlace,
      })),
  };
};

const RETRY_BUTTON = { name: "Try again", enabled: true, afterThePlaces: true };

test("Load that runs", async () => {
  expect(await noticeOf({ loading: true, failed: false, slow: true })).toEqual({
    status: ["Loading…"],
    alert: [""],
    buttons: [],
  });
});

test("Load that failed", async () => {
  expect(await noticeOf({ loading: false, failed: true, slow: false })).toEqual({
    status: [""],
    alert: [MESSAGE],
    buttons: [RETRY_BUTTON],
  });
});

test("New try after a failure", async () => {
  expect(await noticeOf({ loading: true, failed: true, slow: true })).toEqual({
    status: ["Loading…"],
    alert: [""],
    buttons: [RETRY_BUTTON],
  });
});
