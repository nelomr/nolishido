// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Which signs of the words of a line go with the value that they touch.
import { expect, test } from "vite-plus/test";

import { type SignedPiece, valueSigns } from "../src/blocks/value-signs.ts";
import type { TextPiece } from "../src/index.ts";

/** A line as it is written here, where each value is between braces: `On loan: {12}, at the desk`. */
const piecesOf = (written: string): TextPiece[] =>
  written
    .split(/(\{[^}]*\})/)
    .filter((part) => part !== "")
    .map((part) =>
      part.startsWith("{")
        ? { kind: "value", text: part.slice(1, -1), form: "number" }
        : { kind: "words", text: part },
    );

/** Each part that is drawn, where a value is between braces and has its signs outside them. */
const drawnParts = (written: string): string[] =>
  valueSigns(piecesOf(written)).map((piece) =>
    piece.kind === "value" ? `${piece.before}{${piece.text}}${piece.after}` : piece.text,
  );

interface Case {
  readonly line: string;
  readonly parts: readonly string[];
}

test.each<Case>([
  { line: "{12}, or more", parts: ["{12},", " or more"] },
  { line: "{12}) or more", parts: ["{12})", " or more"] },
  { line: "{12}… or more", parts: ["{12}…", " or more"] },
  // Ends a part of a sentence in another writing.
  { line: "{12}، أو أكثر", parts: ["{12}،", " أو أكثر"] },
  // Written with no spaces: a letter always follows its signs.
  { line: "{12}、または", parts: ["{12}、", "または"] },
  {
    line: "{1}. {2}, {3}: {4}; {5}! {6}?",
    parts: ["{1}.", " ", "{2},", " ", "{3}:", " ", "{4};", " ", "{5}!", " ", "{6}?"],
  },
])("A sign that closes or ends goes with the value before it: $line", ({ line, parts }) => {
  expect(drawnParts(line)).toEqual(parts);
});

test.each<Case>([
  { line: "at the desk ({12}", parts: ["at the desk ", "({12}"] },
  { line: "at the desk ¿{12}", parts: ["at the desk ", "¿{12}"] },
  { line: "at the desk ¡{12}", parts: ["at the desk ", "¡{12}"] },
])("A sign that opens goes with the value after it: $line", ({ line, parts }) => {
  expect(drawnParts(line)).toEqual(parts);
});

test.each<Case>([
  // Each of these opens in one language and closes in another.
  { line: "am „{12}“ heute", parts: ["am ", "„{12}“", " heute"] },
  { line: "am »{12}« heute", parts: ["am ", "»{12}«", " heute"] },
  { line: 'on "{12}" today', parts: ["on ", '"{12}"', " today"] },
  { line: "on '{12}' today", parts: ["on ", "'{12}'", " today"] },
  { line: "on (“{12}”), today", parts: ["on ", "(“{12}”),", " today"] },
])("A quote goes with the value that it is around: $line", ({ line, parts }) => {
  expect(drawnParts(line)).toEqual(parts);
});

test.each<Case>([
  { line: "({12}’s shelf)", parts: ["({12}", "’s shelf)"] },
  { line: "({12}’90)", parts: ["({12}", "’90)"] },
  { line: "l’{12}, ici", parts: ["l’", "{12},", " ici"] },
  { line: '7"{12}, here', parts: ['7"', "{12},", " here"] },
  { line: '{12}."Next', parts: ["{12}.", '"Next'] },
  { line: "'{12}'s shelf", parts: ["'{12}", "'s shelf"] },
  { line: "l'{12}', ici", parts: ["l'", "{12}',", " ici"] },
])("A quote stays with the letter or digit that it touches: $line", ({ line, parts }) => {
  expect(drawnParts(line)).toEqual(parts);
});

test.each<Case>([
  { line: "{12}.50 each", parts: ["{12}", ".50 each"] },
  { line: "{12},5 km", parts: ["{12}", ",5 km"] },
  { line: "{10}:30", parts: ["{10}", ":30"] },
  { line: "{12};a", parts: ["{12}", ";a"] },
  { line: "{12}!a", parts: ["{12}", "!a"] },
  { line: "{library}?page=2", parts: ["{library}", "?page=2"] },
  { line: "{library}.example.com", parts: ["{library}", ".example.com"] },
])("A sign inside a figure, an hour or an address is not taken: $line", ({ line, parts }) => {
  expect(drawnParts(line)).toEqual(parts);
});

test.each<Case>([
  { line: "{12}...and more", parts: ["{12}", "...and more"] },
  { line: "{12}?!word", parts: ["{12}", "?!word"] },
  { line: "{12}... and", parts: ["{12}...", " and"] },
  { line: "{12}?!", parts: ["{12}?!"] },
])("Run of signs after a value: $line", ({ line, parts }) => {
  expect(drawnParts(line)).toEqual(parts);
});

test.each<Case>([
  { line: "({12}%)", parts: ["({12}", "%)"] },
  { line: "({12}/15)", parts: ["({12}", "/15)"] },
  { line: "({12}$)", parts: ["({12}", "$)"] },
  { line: "({12}th)", parts: ["({12}", "th)"] },
  { line: "({12}5)", parts: ["({12}", "5)"] },
  { line: "(%{12})", parts: ["(%", "{12})"] },
  { line: "(3/{12})", parts: ["(3/", "{12})"] },
  { line: "($" + "{12})", parts: ["($", "{12})"] },
  { line: "(v{12})", parts: ["(v", "{12})"] },
  { line: "(5{12})", parts: ["(5", "{12})"] },
  // What a space parts from a value does not touch it.
  { line: "({12} ), here", parts: ["({12}", " ), here"] },
])("What says something by itself is never taken: $line", ({ line, parts }) => {
  expect(drawnParts(line)).toEqual(parts);
});

test.each<Case>([
  { line: "{12} ({34})", parts: ["{12}", " ", "({34})"] },
  { line: "{12})({34}", parts: ["{12})", "({34}"] },
  { line: '{12}"{34}.', parts: ['{12}"', "{34}."] },
  { line: '{12}, "{34}"', parts: ["{12},", " ", '"{34}"'] },
  { line: "{12}’s {34}.", parts: ["{12}", "’s ", "{34}."] },
])("Between two values, the one before takes first: $line", ({ line, parts }) => {
  expect(drawnParts(line)).toEqual(parts);
});

const joined = (pieces: readonly (TextPiece | SignedPiece)[]): string =>
  pieces
    .map((piece) => ("before" in piece ? piece.before + piece.text + piece.after : piece.text))
    .join("");

test("The parts joined are the same text, and each value is as it came", () => {
  const values = [
    { text: "(“Atlas”),", form: "text" },
    { text: "", form: "missing" },
    { text: "12 books", form: "number" },
  ] as const;
  const [first, second, third] = values.map((value) => ({ kind: "value", ...value }) as const);
  const pieces: TextPiece[] = [
    { kind: "words", text: `📚${"(“".repeat(200)}` },
    ...(first === undefined ? [] : [first]),
    { kind: "words", text: `${"”)".repeat(200)}📚` },
    ...(second === undefined ? [] : [second]),
    { kind: "words", text: ", " },
    ...(third === undefined ? [] : [third]),
    { kind: "words", text: "." },
  ];

  const drawn = valueSigns(pieces);
  const drawnValues = drawn.filter((piece) => piece.kind === "value");

  expect({
    reads: joined(drawn),
    values: drawnValues.map(({ text, form }) => ({ text, form })),
    signs: drawnValues.map(({ before, after }) => [before.length, after.length]),
  }).toEqual({
    reads: joined(pieces),
    values,
    signs: [
      [400, 400],
      [0, 1],
      [0, 1],
    ],
  });
});
