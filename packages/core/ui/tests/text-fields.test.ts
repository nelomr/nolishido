// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";
import { h } from "vue";

import { FieldRow, TextArea, TextInput } from "../src/index.ts";
import {
  descriptionOf,
  elementsByTag,
  type MarkupElement,
  markedTexts,
  readMarkup,
  rendered,
  textOf,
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

test("Label of data and error of the app", async () => {
  const props = {
    modelValue: "",
    label: "Titre du livre",
    labelLang: "fr",
    hint: "Le tour du monde",
    hintLang: "fr",
    hintLead: "For example:",
    error: ERROR,
  };
  const drawnAs = async (component: typeof TextInput, tag: string) => {
    const root = readMarkup(await rendered(component, props));
    return {
      marked: markedTexts(root),
      described: elementsByTag(root, tag).map((element) => descriptionOf(root, element)),
    };
  };

  const fields = {
    field: await drawnAs(TextInput, "input"),
    area: await drawnAs(TextArea, "textarea"),
  };

  const expected = {
    marked: [
      { lang: "fr", text: props.label },
      { lang: "fr", text: props.hint },
    ],
    described: [`For example: ${props.hint} ${ERROR}`],
  };
  expect(fields).toEqual({ field: expected, area: expected });
});

test("Words of the app after a hint", async () => {
  const after = "It can be left empty.";
  const first = {
    modelValue: "",
    label: "Title",
    hint: "Le tour du monde",
    hintLang: "fr",
    hintAfter: after,
    error: ERROR,
  };
  const second = { modelValue: "", label: "Shelf mark", hintAfter: after };
  const page = { render: () => h("main", [h(TextInput, first), h(TextInput, second)]) };

  const root = readMarkup(await rendered(page));

  expect({
    described: elementsByTag(root, "input").map((input) => descriptionOf(root, input)),
    marked: markedTexts(root),
  }).toEqual({
    described: [`${first.hint} ${after} ${ERROR}`, after],
    marked: [{ lang: "fr", text: first.hint }],
  });
});

test("Field named by its row", async () => {
  const namedByItsRow = (rest: Record<string, unknown>) => ({
    default: ({ labelId }: { labelId: string }) =>
      h(TextInput, { modelValue: "", labelledBy: labelId, ...rest }),
  });
  const list = {
    render: () =>
      h("dl", [
        h(FieldRow, { label: "Copies" }, namedByItsRow({})),
        h(FieldRow, { label: "Shelf" }, namedByItsRow({ label: "Place" })),
      ]),
  };

  const root = readMarkup(await rendered(list));

  expect({
    names: elementsByTag(root, "input").map((input) => visibleNameOfField(root, input)),
    labels: elementsByTag(root, "label").map(textOf),
  }).toEqual({ names: ["Copies", "Shelf"], labels: [] });
});

test("Field with a unit", async () => {
  const fields = await fieldsOf({
    label: "Weight of the book",
    unit: "kg",
    hint: HINT,
    error: ERROR,
  });

  expect(fields.map(({ name, description }) => ({ name, description }))).toEqual([
    { name: "Weight of the book", description: `kg ${HINT} ${ERROR}` },
  ]);
});
