// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { ScreenHeader } from "../src/index.ts";
import {
  elementsIn,
  exposedTextOf,
  type MarkupElement,
  readMarkup,
  rendered,
} from "./rendered-markup.ts";

const isFirstLevelHeading = ({ tag, attributes }: MarkupElement): boolean =>
  tag === "h1" || (attributes.get("role") === "heading" && attributes.get("aria-level") === "1");

test("Title of a screen", async () => {
  const root = readMarkup(await rendered(ScreenHeader, { title: "About" }));

  const headings = elementsIn(root).filter(isFirstLevelHeading);

  expect(headings.map(exposedTextOf)).toEqual(["About"]);
});
