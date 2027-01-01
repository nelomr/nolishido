// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import {
  TableBlock,
  type TableColumn,
  type TableRow,
  type TableTexts,
  type ValueForm,
} from "../src/index.ts";
import {
  childElements,
  drawnTexts,
  elementsByTag,
  elementsIn,
  type MarkupElement,
  readMarkup,
  referenced,
  rendered,
  textOf,
} from "./rendered-markup.ts";

const WORDS: TableTexts = { empty: "No loans yet", waiting: "Not here yet" };

const column = (id: string, label: string, kind: TableColumn["kind"] = "text"): TableColumn => ({
  id,
  label,
  kind,
});

const cell = (text: string, form: ValueForm = "text") => ({ text, form });

const drawn = async (
  columns: readonly TableColumn[],
  rows: readonly TableRow[],
): Promise<MarkupElement> =>
  readMarkup(await rendered(TableBlock, { name: "Loans", columns, rows, texts: WORDS }));

/** The cells of each row of the head or of the body. */
const rowsOf = (root: MarkupElement, part: "thead" | "tbody"): MarkupElement[][] =>
  elementsByTag(root, part)
    .flatMap((found) => elementsByTag(found, "tr"))
    .map(childElements);

/** What each row reads, cell by cell, with the kind of each cell. */
const readRows = (root: MarkupElement, part: "thead" | "tbody"): string[][][] =>
  rowsOf(root, part).map((cells) => cells.map((found) => [found.tag, textOf(found)]));

const bodyTexts = (root: MarkupElement): string[][] =>
  rowsOf(root, "tbody").map((cells) => cells.map(textOf));

/** The name that a table is read with. */
const nameOf = (root: MarkupElement, table: MarkupElement): string => {
  const labelledBy = table.attributes.get("aria-labelledby");
  if (labelledBy !== undefined) {
    return referenced(root, labelledBy).map(textOf).join(" ");
  }
  return (
    table.attributes.get("aria-label") ?? elementsByTag(table, "caption").map(textOf).join(" ")
  );
};

test("Three forms", async () => {
  const root = await drawn(
    [column("fine", "Fine", "number"), column("branch", "Branch"), column("reader", "Last reader")],
    [
      {
        id: "one",
        cells: {
          fine: cell("0.50", "number"),
          branch: cell("Old town"),
          reader: cell("not available", "missing"),
        },
      },
    ],
  );

  expect(bodyTexts(root)).toEqual([["0.50", "Old town", "not available"]]);
});

test("Value that looks like something else", async () => {
  const root = await drawn(
    [column("mark", "Mark"), column("record", "Record")],
    [{ id: "one", cells: { mark: cell("<b>x</b>"), record: cell("https://books.example/1") } }],
  );
  const made = elementsIn(root).filter(
    ({ tag, attributes }) => tag === "b" || tag === "a" || attributes.has("href"),
  );

  expect({ read: bodyTexts(root), made }).toEqual({
    read: [["<b>x</b>", "https://books.example/1"]],
    made: [],
  });
});

test("Cells by the id of their column", async () => {
  const root = await drawn(
    [column("title", "Title"), column("copies", "Copies", "number")],
    [
      { id: "globe", cells: { copies: cell("3", "number"), title: cell("Globe") } },
      { id: "atlas", cells: { copies: cell("9", "number"), title: cell("Atlas") } },
    ],
  );

  expect({
    named: elementsByTag(root, "table").map((table) => nameOf(root, table)),
    head: readRows(root, "thead"),
    body: readRows(root, "tbody"),
  }).toEqual({
    named: ["Loans"],
    head: [
      [
        ["th", "Title"],
        ["th", "Copies"],
      ],
    ],
    body: [
      [
        ["th", "Globe"],
        ["td", "3"],
      ],
      [
        ["th", "Atlas"],
        ["td", "9"],
      ],
    ],
  });
});

// The ids of columns come from data, so one can be the name of what every object already has.
test("Column named as a member of every object", async () => {
  const columns = [
    column("title", "Title"),
    column("__proto__", "Shelf"),
    column("constructor", "Maker"),
  ];
  const own: TableRow["cells"] = Object.fromEntries([
    ["title", cell("Atlas")],
    ["__proto__", cell("North")],
    ["constructor", cell("Town press")],
  ]);
  const root = await drawn(columns, [
    { id: "with", cells: own },
    { id: "without", cells: { title: cell("Globe") } },
  ]);
  const lacking = rowsOf(root, "tbody").at(1)?.slice(1) ?? [];

  expect({
    read: bodyTexts(root),
    insideTheLacking: lacking.flatMap(elementsIn).map(({ tag }) => tag),
  }).toEqual({
    read: [
      ["Atlas", "North", "Town press"],
      ["Globe", "", ""],
    ],
    insideTheLacking: [],
  });
});

test("Table with no rows", async () => {
  const root = await drawn([column("title", "Title"), column("copies", "Copies", "number")], []);

  expect({
    head: readRows(root, "thead").map((cells) => cells.map(([, text]) => text)),
    body: rowsOf(root, "tbody").map((cells) =>
      cells.map((found) => [textOf(found), found.attributes.get("colspan")]),
    ),
    said: drawnTexts(root).filter(({ text }) => text === WORDS.empty).length,
  }).toEqual({
    head: [["Title", "Copies"]],
    body: [[[WORDS.empty, "2"]]],
    said: 1,
  });
});
