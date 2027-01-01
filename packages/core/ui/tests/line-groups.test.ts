// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { lineGroups } from "../src/blocks/line-groups.ts";
import type { TextPiece } from "../src/index.ts";

const pieces = (name: string, count: string): TextPiece[] => [
  { kind: "words", text: `${name}: ` },
  { kind: "value", text: count, form: "number" },
];

test("Lists apart", () => {
  const [loans, atlases, maps] = [
    pieces("Loans", "12"),
    pieces("Atlases", "3"),
    pieces("Maps", "9"),
  ];
  const [waiting, globes, novels, scores] = [
    pieces("Waiting", "4"),
    pieces("Globes", "1"),
    pieces("Novels", "5"),
    pieces("Scores", "2"),
  ];

  const groups = lineGroups([
    { kind: "sentence", pieces: loans },
    { kind: "item", pieces: atlases },
    { kind: "item", pieces: maps },
    { kind: "note", text: "Only the first are listed." },
    { kind: "sentence", pieces: waiting },
    { kind: "item", pieces: globes },
    { kind: "item", pieces: novels },
    { kind: "item", pieces: scores },
  ]);

  expect(groups).toEqual([
    { kind: "sentence", pieces: loans },
    { kind: "list", items: [atlases, maps] },
    { kind: "note", text: "Only the first are listed." },
    { kind: "sentence", pieces: waiting },
    { kind: "list", items: [globes, novels, scores] },
  ]);
});
