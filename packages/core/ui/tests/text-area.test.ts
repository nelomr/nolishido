// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { TextArea } from "../src/index.ts";
import {
  descriptionOf,
  elementsByTag,
  readMarkup,
  rendered,
  visibleNameOfField,
} from "./rendered-markup.ts";

const HINT = "What the book is about";
const ERROR = "Write at least one line";

test("Label, hint and error", async () => {
  const props = { modelValue: "", label: "Summary", hint: HINT, error: ERROR };

  const root = readMarkup(await rendered(TextArea, props));
  const fields = elementsByTag(root, "textarea").map((area) => ({
    name: visibleNameOfField(root, area),
    hint: descriptionOf(root, area).includes(HINT),
    error: descriptionOf(root, area).includes(ERROR),
    invalid: (area.attributes.get("aria-invalid") ?? "false") !== "false",
  }));

  expect(fields).toEqual([{ name: "Summary", hint: true, error: true, invalid: true }]);
});
