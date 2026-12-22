// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// What the page of the neutral shell declares. The theme of the window is checked in Rust.
import { readFileSync } from "node:fs";

import { expect, test } from "vite-plus/test";

const PAGE = new URL("../index.html", import.meta.url);

/** The `content` of every colour scheme declaration of the page. */
const declaredColourSchemes = (): (string | undefined)[] => {
  const page = readFileSync(PAGE, "utf8").replaceAll(/<!--[\s\S]*?-->/g, "");
  return [...page.matchAll(/<meta\b[^>]*>/gi)]
    .map(([tag]) => tag)
    .filter((tag) => /\bname\s*=\s*["']color-scheme["']/i.test(tag))
    .map((tag) => /\bcontent\s*=\s*["']([^"']*)["']/i.exec(tag)?.[1]);
};

test("Window of each app", () => {
  expect(declaredColourSchemes()).toEqual(["light"]);
});
