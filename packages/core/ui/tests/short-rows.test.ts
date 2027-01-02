// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Which lists have rows many and short enough for two columns.
import { expect, test } from "vite-plus/test";

import { hasShortRows } from "../src/blocks/short-rows.ts";
import type { TextPiece } from "../src/blocks/text-line.ts";

type Row = readonly TextPiece[];

const words = (text: string): TextPiece => ({ kind: "words", text });

const value = (text: string): TextPiece => ({ kind: "value", text, form: "text" });

const sixOf = (row: Row): Row[] => Array.from({ length: 6 }, () => row);

test("Characters counted over the whole row, values included", () => {
  // The words of a row take 16 or 18 characters, and its value what is left.
  const twenty = [words("Copies of Dune: "), value("1284")];
  const twentyOne = [words("Copies of Dune: "), value("12845")];
  // 20 characters, one of which takes two UTF-16 units.
  const withTwoUnits = [words("Shelf of the sign "), value("\u{1D538}B")];
  const shortRows = sixOf(twenty).slice(1);

  expect({
    sixRows: hasShortRows(sixOf(twenty)),
    fiveRows: hasShortRows(shortRows),
    oneRowOf21: hasShortRows([...shortRows, twentyOne]),
    oneRowWithTwoUnits: hasShortRows([...shortRows, withTwoUnits]),
    wideLetters: hasShortRows(sixOf([value("W".repeat(20))])),
    narrowLetters: hasShortRows(sixOf([value("i".repeat(21))])),
  }).toEqual({
    sixRows: true,
    fiveRows: false,
    oneRowOf21: false,
    oneRowWithTwoUnits: true,
    wideLetters: true,
    narrowLetters: false,
  });
});
