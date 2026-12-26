// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";
import { h } from "vue";

import { AppButton, AppNotice, ScreenHeader } from "../src/index.ts";
import {
  descriptionOf,
  elementsByTag,
  elementsIn,
  exposedTextOf,
  isHidden,
  type MarkupElement,
  nameOfButton,
  readMarkup,
  rendered,
  textOf,
} from "./rendered-markup.ts";

const isFirstLevelHeading = ({ tag, attributes }: MarkupElement): boolean =>
  tag === "h1" || (attributes.get("role") === "heading" && attributes.get("aria-level") === "1");

test("Title of a screen", async () => {
  const root = readMarkup(await rendered(ScreenHeader, { title: "About" }));

  const headings = elementsIn(root).filter(isFirstLevelHeading);

  expect(headings.map(exposedTextOf)).toEqual(["About"]);
});

/** Where an element is with respect to the heading of the screen. */
const placeOf = (root: MarkupElement, element: MarkupElement) => {
  const all = elementsIn(root);
  const [heading] = all.filter(isFirstLevelHeading);
  const inside = heading !== undefined && elementsIn(heading).includes(element);
  return {
    insideTheHeading: inside,
    afterTheHeading:
      heading !== undefined && !inside && all.indexOf(element) > all.indexOf(heading),
  };
};

test("Control beside the title", async () => {
  const slots = { aside: () => h(AppButton, { label: "Edit" }) };
  const header = { render: () => h(ScreenHeader, { title: "Details" }, slots) };

  const root = readMarkup(await rendered(header));

  expect({
    headings: elementsIn(root).filter(isFirstLevelHeading).map(exposedTextOf),
    controls: elementsByTag(root, "button").map((button) => ({
      name: nameOfButton(root, button),
      ...placeOf(root, button),
    })),
  }).toEqual({
    headings: ["Details"],
    controls: [{ name: "Edit", insideTheHeading: false, afterTheHeading: true }],
  });
});

test("Note beside the title", async () => {
  const note = "Nothing sent yet";

  const root = readMarkup(await rendered(ScreenHeader, { title: "Details", note }));
  const shown = elementsIn(root).filter(
    (element) => textOf(element) === note && !isHidden(element),
  );

  expect({
    headings: elementsIn(root)
      .filter(isFirstLevelHeading)
      .map((heading) => ({
        name: exposedTextOf(heading),
        description: descriptionOf(root, heading),
      })),
    shown: shown.length > 0,
    beside: shown.map((element) => placeOf(root, element).afterTheHeading),
  }).toEqual({
    headings: [{ name: "Details", description: note }],
    shown: true,
    beside: shown.map(() => true),
  });
});

test("Title and a notice", async () => {
  const note = "Nothing sent yet";
  const [first, second] = ["The pack changed.", "The yes was stopped."];
  const page = {
    render: () =>
      h("main", [
        h(ScreenHeader, { title: "Plan", note, describedBy: "changed" }),
        h(AppNotice, { id: "changed", tone: "warning", text: first }),
        h(ScreenHeader, { title: "Loans", describedBy: "stopped" }),
        h(AppNotice, { id: "stopped", tone: "error", text: second }),
      ]),
  };

  const root = readMarkup(await rendered(page));

  expect({
    descriptions: elementsIn(root)
      .filter(isFirstLevelHeading)
      .map((heading) => descriptionOf(root, heading)),
    times: [first, second].map((text) => textOf(root).split(text).length - 1),
  }).toEqual({
    descriptions: [`${note} ${first}`, second],
    times: [1, 1],
  });
});
