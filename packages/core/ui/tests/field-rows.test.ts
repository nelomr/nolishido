// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";
import { h } from "vue";

import { FieldRow } from "../src/index.ts";
import {
  childElements,
  elementsByTag,
  type MarkupElement,
  readMarkup,
  rendered,
  textOf,
} from "./rendered-markup.ts";

/** The terms and descriptions of a list; HTML lets one `div` group them, and no deeper element. */
const entriesOf = (list: MarkupElement): string[] =>
  childElements(list)
    .flatMap((child) => (child.tag === "div" ? childElements(child) : [child]))
    .filter(({ tag }) => tag === "dt" || tag === "dd")
    .map((entry) => `${entry.tag}: ${textOf(entry)}`);

test("Label and value", async () => {
  const list = { render: () => h("dl", [h(FieldRow, { label: "Version", value: "0.5.0" })]) };

  const lists = elementsByTag(readMarkup(await rendered(list)), "dl");

  expect(lists.map(entriesOf)).toEqual([["dt: Version", "dd: 0.5.0"]]);
});
