// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The states that hold the longest texts: long values with no space, long names and units, and ten rows.
import { h, type VNode } from "vue";

import { AppButton, FieldRow, TextInput, type TextLine, type TextPiece } from "../src/index.ts";
import type { ComponentState, Text } from "./component-examples.ts";

/** What a row of the list holds: its name, and its value, its field or nothing to press. */
interface Row {
  readonly name: string;
  readonly value?: string;
  /** The places of the label of the button of the help of its field, and of that help. */
  readonly field?: readonly [hintLabel: string, hint: string];
  readonly still?: boolean;
}

const TEN_ROWS: readonly Row[] = [
  { name: "branchName", value: "branchValue" },
  { name: "name40", value: "value75" },
  { name: "shelfName", value: "value75" },
  { name: "roomName", field: ["hintLabel", "hint"] },
  { name: "dayName", value: "dayValue", still: true },
  { name: "branchName", value: "sentenceValue" },
  { name: "shelfName", value: "branchValue" },
  { name: "name40", value: "dayValue" },
  { name: "roomName", value: "value75" },
  { name: "dayName", value: "branchValue" },
];

const fieldRow = (text: Text, row: Row, id: string): VNode => {
  const { name, value, field, still = false } = row;
  const label = text(name);
  const button = (place: string, variant: string, labelId: string) =>
    h(AppButton, { label: text(place), variant, "aria-describedby": labelId });
  if (field === undefined) {
    const change = ({ labelId }: { labelId: string }) => button("change", "quiet", labelId);
    const action = still ? {} : { action: change };
    return h(FieldRow, { label, value: text(value ?? "branchValue") }, action);
  }
  const [hintLabel, hint] = field;
  // A row that is open has, in the place of its value, its field and then the button that keeps what
  // is written and the one that leaves it.
  const body = ({ labelId }: { labelId: string }) =>
    h("div", { class: "long-rows__open" }, [
      h(TextInput, {
        id,
        modelValue: "",
        labelledBy: labelId,
        size: "short",
        hint: text(hint),
        hintLabel: text(hintLabel),
      }),
      h("span", { class: "long-rows__pair" }, [
        button("save", "secondary", labelId),
        button("cancel", "quiet", labelId),
      ]),
    ]);
  return h(FieldRow, { label, labelFor: id }, { default: body });
};

const rows = (name: string, listClass: string, id: string): ComponentState => ({
  name,
  wide: true,
  drawing: (text) => ({
    component: () =>
      h(
        "dl",
        { class: listClass },
        TEN_ROWS.map((row, index) => fieldRow(text, row, `${id}-${index}`)),
      ),
    props: {},
  }),
});

export const LONG_ROW_STATES: readonly ComponentState[] = [
  rows("ten rows, each with its button", "long-rows", "plain-row"),
  rows("ten rows, with the sizes that an app gives", "long-rows long-rows--sized", "sized-row"),
  rows("ten rows, in a column 300 px wide", "long-rows long-rows--narrow", "narrow-row"),
];

const shortField = (name: string, places: readonly string[], short: boolean): ComponentState => ({
  name,
  wide: true,
  drawing: (text) => ({
    component: TextInput,
    props: {
      modelValue: "",
      label: text("label"),
      ...(short ? { size: "short" } : {}),
      ...Object.fromEntries(places.map((place) => [place, text(place)])),
    },
  }),
});

export const LONG_FIELD_STATES: readonly ComponentState[] = [
  shortField("short, with a help one press away", ["unit", "hint", "hintLabel"], true),
  shortField("short, with a unit of 40 characters", ["unit", "hint", "hintLabel"], true),
  shortField("as wide as a long value asks", ["modelValue", "unit", "hint", "hintLabel"], false),
];

type Lines = (text: Text) => readonly TextLine[];

const words = (text: Text, place: string): TextPiece => ({ kind: "words", text: text(place) });

const item = (text: Text, named: string, place: string): TextLine => ({
  kind: "item",
  pieces: [words(text, named), { kind: "value", text: text(place), form: "text" }],
});

const ten = (named: readonly string[], place: string): Lines => {
  return (text) =>
    Array.from({ length: 10 }, (_row, index) =>
      item(text, named[index % named.length] ?? "atlases", place),
    );
};

/** The sentence that says what a list holds. */
const title = (text: Text, place: string): TextLine => ({
  kind: "sentence",
  pieces: [words(text, place)],
});

const titled =
  (place: string, lines: Lines): Lines =>
  (text) => [title(text, place), ...lines(text)];

const SHORT_NAMES = ["atlases", "maps"];

export const LONG_BLOCK_LINES: readonly (readonly [name: string, lines: Lines])[] = [
  ["with ten short rows", titled("onLoan", ten(SHORT_NAMES, "atlasCount"))],
  ["with ten long rows", titled("marksAndReaders", ten(["shelfMark", "lastReader"], "longMark"))],
  [
    "with a short list, its note and a second list",
    (text) => [
      title(text, "onLoan"),
      ...ten(SHORT_NAMES, "atlasCount")(text),
      { kind: "note", text: text("leftOut") },
      title(text, "alsoByPost"),
      item(text, "maps", "mapCount"),
      item(text, "atlases", "atlasCount"),
      {
        kind: "sentence",
        pieces: [words(text, "backBy"), { kind: "value", text: text("returnDay"), form: "text" }],
      },
    ],
  ],
  [
    "with a list from right to left",
    (text) => [
      title(text, "arabicListTitle"),
      ...ten(["arabicOnLoan", "arabicBranch"], "loans")(text),
      { kind: "note", text: text("arabicNote") },
    ],
  ],
];
