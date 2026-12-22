// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";
import { h } from "vue";

import { TextInput } from "../src/index.ts";
import {
  descriptionOf,
  elementsByTag,
  type MarkupElement,
  readMarkup,
  rendered,
  visibleNameOfField,
} from "./rendered-markup.ts";

const HINT = "As it is written on the card";
const ERROR = "Write at least one letter";

const fieldsIn = (root: MarkupElement) =>
  elementsByTag(root, "input").map((input) => ({
    name: visibleNameOfField(root, input),
    description: descriptionOf(root, input),
    invalid: (input.attributes.get("aria-invalid") ?? "false") !== "false",
  }));

const fieldsOf = async (props: Record<string, unknown>) =>
  fieldsIn(readMarkup(await rendered(TextInput, { modelValue: "", label: "Name", ...props })));

test("Label and hint", async () => {
  const fields = await fieldsOf({ hint: HINT });

  expect(fields).toEqual([{ name: "Name", description: HINT, invalid: false }]);
});

test("Error", async () => {
  const fields = await fieldsOf({ hint: HINT, error: ERROR });

  expect(
    fields.map(({ invalid, description }) => ({
      invalid,
      hint: description.includes(HINT),
      error: description.includes(ERROR),
    })),
  ).toEqual([{ invalid: true, hint: true, error: true }]);
});

test("Two fields on one screen", async () => {
  const first = { modelValue: "", label: "Name", hint: "First hint", error: "First error" };
  const second = { modelValue: "", label: "Name", hint: "Second hint", error: "Second error" };
  const page = { render: () => h("main", [h(TextInput, first), h(TextInput, second)]) };
  const texts = [first.hint, first.error, second.hint, second.error];

  const fields = fieldsIn(readMarkup(await rendered(page)));

  expect(
    fields.map(({ name, description }) => ({
      name,
      tells: texts.filter((text) => description.includes(text)),
    })),
  ).toEqual([
    { name: "Name", tells: [first.hint, first.error] },
    { name: "Name", tells: [second.hint, second.error] },
  ]);
});
