// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";
import { h } from "vue";

import { StatusBadge } from "../src/index.ts";
import {
  elementsIn,
  exposedTextOf,
  type MarkupElement,
  readMarkup,
  rendered,
} from "./rendered-markup.ts";

const CONTROL_TAGS = new Set(["a", "button", "input", "select", "textarea", "summary"]);

const isControl = ({ tag, attributes }: MarkupElement): boolean =>
  CONTROL_TAGS.has(tag) || attributes.has("role") || attributes.has("tabindex");

test("Badge in a row", async () => {
  const line = {
    render: () => h("div", [h("bdi", "0.5.0"), " ", h(StatusBadge, { label: "ready" })]),
  };

  const root = readMarkup(await rendered(line));

  expect({
    read: exposedTextOf(root),
    controls: elementsIn(root).filter(isControl),
  }).toEqual({ read: "0.5.0 ready", controls: [] });
});
