// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";
import { h } from "vue";

import { FieldRow, TextArea, TextInput } from "../src/index.ts";
import {
  descriptionOf,
  elementsByTag,
  elementsIn,
  type MarkupElement,
  markedTexts,
  nameOfButton,
  readMarkup,
  referenced,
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

const NAMED_ERROR = "The shelf “Bibliothèque” is full.";

/** The same sentence as an app draws it, with the name alone marked with its language. */
const withItsName = () => ["The shelf “", h("bdi", { lang: "fr" }, "Bibliothèque"), "” is full."];

/** What a field whose app draws the sentence of its error itself gives, and what it announces. */
const fieldWithSentence = async (props: Record<string, unknown>) => {
  const field = () =>
    h(TextInput, { modelValue: "", label: "Shelf", ...props }, { error: withItsName });
  const root = readMarkup(await rendered({ render: field }));
  return {
    fields: fieldsIn(root),
    announced: elementsIn(root)
      .filter(({ attributes }) => attributes.get("aria-live") === "polite")
      .map(textOf),
    marked: markedTexts(root),
  };
};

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

test("Name in another language inside an error", async () => {
  const field = await fieldWithSentence({ error: NAMED_ERROR });

  expect(field).toEqual({
    fields: [{ name: "Shelf", description: NAMED_ERROR, invalid: true }],
    announced: [NAMED_ERROR],
    marked: [{ lang: "fr", text: "Bibliothèque" }],
  });
});

test("Sentence of the app for an error that is not there", async () => {
  const field = await fieldWithSentence({});

  expect(field).toEqual({
    fields: [{ name: "Shelf", description: "", invalid: false }],
    announced: [""],
    marked: [],
  });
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

const HELP = "What to write";

/** Each element that takes the hint away from sight, itself or something around it. */
const isNotSeen = (element: MarkupElement | null): boolean =>
  element !== null && (element.attributes.has("hidden") || isNotSeen(element.parent));

/** The words of an element without those that are taken from sight. */
const seenTextOf = (element: MarkupElement): string =>
  element.attributes.has("hidden")
    ? ""
    : element.children
        .map((child) => (typeof child === "string" ? child : seenTextOf(child)))
        .join("");

/** Each button, with what it says of itself and what it opens. */
const helpButtonsIn = (root: MarkupElement) =>
  elementsByTag(root, "button").map((button) => ({
    name: nameOfButton(root, button),
    description: descriptionOf(root, button),
    open: button.attributes.get("aria-expanded"),
    opens: referenced(root, button.attributes.get("aria-controls")).map((opened) => ({
      says: textOf(opened),
      seen: !isNotSeen(opened),
    })),
  }));

const helpedField = async (props: Record<string, unknown>) =>
  readMarkup(await rendered(TextInput, { modelValue: "", label: "Name", ...props }));

test("Hint that is not seen", async () => {
  const root = await helpedField({ hint: HINT, hintLabel: HELP });

  const all = elementsIn(root);
  const [label] = elementsByTag(root, "label");
  expect({
    fields: fieldsIn(root),
    buttons: helpButtonsIn(root),
    afterTheLabel: elementsByTag(root, "button").map(
      (button) => label !== undefined && all.indexOf(button) > all.indexOf(label),
    ),
    insideTheLabel: label === undefined ? [] : elementsByTag(label, "button"),
  }).toEqual({
    fields: [{ name: "Name", description: HINT, invalid: false }],
    buttons: [
      { name: HELP, description: "Name", open: "false", opens: [{ says: HINT, seen: false }] },
    ],
    afterTheLabel: [true],
    insideTheLabel: [],
  });
});

test("Button only for a hint that has a name", async () => {
  const drawnWith = async (props: Record<string, unknown>) => {
    const root = await helpedField(props);
    return {
      buttons: elementsByTag(root, "button").length,
      hintSeen: seenTextOf(root).includes(HINT),
    };
  };

  expect({
    both: await drawnWith({ hint: HINT, hintLabel: HELP }),
    noHint: await drawnWith({ hintLabel: HELP }),
    noName: await drawnWith({ hint: HINT }),
  }).toEqual({
    both: { buttons: 1, hintSeen: false },
    noHint: { buttons: 0, hintSeen: false },
    noName: { buttons: 0, hintSeen: true },
  });
});

test("Words around a hint go with it", async () => {
  const props = { hint: HINT, hintLead: "For example:", hintAfter: "It can be left empty." };
  const whole = `For example: ${HINT} It can be left empty.`;

  const root = await helpedField({ ...props, hintLabel: HELP });

  expect({
    fields: fieldsIn(root).map(({ description }) => description),
    opens: helpButtonsIn(root).flatMap(({ opens }) => opens),
  }).toEqual({ fields: [whole], opens: [{ says: whole, seen: false }] });
});

const NAMED_HINT = "It takes “Bibliothèque”.";

/** A hint as an app draws it: a sentence of its own, with an example of data marked. */
const withAnExample = () => ["It takes “", h("bdi", { lang: "fr" }, "Bibliothèque"), "”."];

test("Words in the place of the hint", async () => {
  const drawnWith = async (props: Record<string, unknown>) => {
    const field = () =>
      h(TextInput, { modelValue: "", label: "Shelf", ...props }, { hint: withAnExample });
    const root = readMarkup(await rendered({ render: field }));
    return {
      described: fieldsIn(root).map(({ description }) => description),
      marked: markedTexts(root),
      buttons: elementsByTag(root, "button").length,
    };
  };
  const marked = [{ lang: "fr", text: "Bibliothèque" }];

  expect({
    underTheField: await drawnWith({ hint: NAMED_HINT }),
    onePressAway: await drawnWith({ hint: NAMED_HINT, hintLabel: HELP }),
    withNoHint: await drawnWith({ hintLabel: HELP }),
  }).toEqual({
    underTheField: { described: [NAMED_HINT], marked, buttons: 0 },
    onePressAway: { described: [NAMED_HINT], marked, buttons: 1 },
    withNoHint: { described: [""], marked: [], buttons: 0 },
  });
});

test("Label of data and words of the app", async () => {
  const data = { label: "Titre du livre", labelLang: "fr", labelAfter: "(optional)" };
  const namedByItsRow = {
    default: ({ labelId }: { labelId: string }) =>
      h(TextInput, { modelValue: "", labelledBy: labelId, labelAfter: "(optional)" }),
  };

  const root = await helpedField(data);
  const row = readMarkup(
    await rendered({ render: () => h("dl", h(FieldRow, { label: "Copies" }, namedByItsRow)) }),
  );

  expect({
    names: fieldsIn(root).map(({ name }) => name),
    marked: markedTexts(root),
    inARow: { names: fieldsIn(row).map(({ name }) => name), says: textOf(row) },
  }).toEqual({
    names: ["Titre du livre (optional)"],
    marked: [{ lang: "fr", text: "Titre du livre" }],
    inARow: { names: ["Copies"], says: "Copies" },
  });
});

test("Field with an id of the app", async () => {
  const props = { modelValue: "", label: "Shelf", id: "shelf-field" };

  const root = readMarkup(await rendered(TextInput, props));

  expect(
    elementsByTag(root, "input").map((input) => ({
      id: input.attributes.get("id"),
      name: visibleNameOfField(root, input),
    })),
  ).toEqual([{ id: "shelf-field", name: "Shelf" }]);
});
