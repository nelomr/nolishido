// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// What the page of the neutral shell declares. The theme of the window is checked in Rust.
import { readFileSync } from "node:fs";

import { expect, test } from "vite-plus/test";

import { elementsIn, readMarkup } from "../../../../packages/core/ui/tests/rendered-markup.ts";

const PAGE = new URL("../index.html", import.meta.url);

/** The `content` of every colour scheme declaration of the page. A page tells no case in its names. */
const declaredColourSchemes = (): (string | undefined)[] =>
  elementsIn(readMarkup(readFileSync(PAGE, "utf8").toLowerCase()))
    .filter(({ tag, attributes }) => tag === "meta" && attributes.get("name") === "color-scheme")
    .map(({ attributes }) => attributes.get("content"));

test("Window of each app", () => {
  expect(declaredColourSchemes()).toEqual(["light"]);
});
