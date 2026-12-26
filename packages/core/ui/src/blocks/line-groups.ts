// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { TextLine, TextPiece } from "./text-line.ts";

/** What is drawn as one: a sentence, the list of the items that follow one another, or a note. */
export type LineGroup =
  | { readonly kind: "sentence"; readonly pieces: readonly TextPiece[] }
  | { readonly kind: "list"; readonly items: readonly (readonly TextPiece[])[] }
  | { readonly kind: "note"; readonly text: string };

/** The lines in the order given, with the items that follow one another as one list. */
export function lineGroups(lines: readonly TextLine[]): readonly LineGroup[] {
  const groups: LineGroup[] = [];
  // The items of the list that the next item goes in, if the line before was one.
  let items: (readonly TextPiece[])[] | undefined;
  for (const line of lines) {
    if (line.kind !== "item") {
      items = undefined;
      groups.push(line.kind === "note" ? line : { kind: "sentence", pieces: line.pieces });
    } else if (items === undefined) {
      items = [line.pieces];
      groups.push({ kind: "list", items });
    } else {
      items.push(line.pieces);
    }
  }
  return groups;
}
