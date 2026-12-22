// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { AppIcon } from "../src/index.ts";
import { ICON_NAMES } from "./component-examples.ts";
import { elementsByTag, isHidden, readMarkup, rendered } from "./rendered-markup.ts";

test("Icon for a screen reader", async () => {
  const icons = await Promise.all(
    ICON_NAMES.map(async (name) => {
      const drawings = elementsByTag(readMarkup(await rendered(AppIcon, { name })), "svg");
      return {
        name,
        drawn: drawings.length > 0,
        exposed: drawings.filter((drawing) => !isHidden(drawing)).length,
      };
    }),
  );

  expect(icons).toEqual(ICON_NAMES.map((name) => ({ name, drawn: true, exposed: 0 })));
});
