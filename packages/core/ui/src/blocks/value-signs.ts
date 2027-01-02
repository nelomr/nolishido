// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { ShownValue } from "../atoms/shown-value.ts";
import type { TextPiece } from "./text-line.ts";

/** A part of a line as it is drawn: words, or a value with the signs that touch it. */
export type SignedPiece =
  | { readonly kind: "words"; readonly text: string }
  | ({ readonly kind: "value"; readonly before: string; readonly after: string } & ShownValue);

/** What ends a part of a sentence or closes, always. */
const CLOSES = /^[\p{Terminal_Punctuation}\p{Pe}\u2026]$/u;

/** What opens, always: a bracket, and the inverted marks of Spanish. */
const OPENS = /^[\p{Ps}\u00BF\u00A1]$/u;

/** The same quote opens in one language and closes in another. */
const QUOTE = /^[\p{Pi}\p{Pf}"]$/u;

/** With the marks, which are part of the letter that they are on. */
const LETTER_OR_DIGIT = /^[\p{L}\p{M}\p{N}]$/u;

/**
 * The signs that touch a value, from the nearest one. A quote is one only when what is at its other
 * side is no letter nor digit, so that an apostrophe stays with its word.
 */
function signsFrom(nearestFirst: readonly string[], always: RegExp): readonly string[] {
  const end = nearestFirst.findIndex(
    (character, at) =>
      !always.test(character) &&
      !(QUOTE.test(character) && !LETTER_OR_DIGIT.test(nearestFirst[at + 1] ?? "")),
  );
  return end === -1 ? nearestFirst : nearestFirst.slice(0, end);
}

/** The words between two values: what closes after the first, what opens before the second, the rest. */
interface SharedWords {
  readonly closes: string;
  readonly rest: string;
  readonly opens: string;
}

/** The value before takes first, and the one after takes of what is left. */
function shareOut(text: string, hasBefore: boolean, hasAfter: boolean): SharedWords {
  const closes = hasBefore ? signsFrom(Array.from(text), CLOSES).join("") : "";
  const left = text.slice(closes.length);
  const opens = hasAfter
    ? signsFrom(Array.from(left).toReversed(), OPENS).toReversed().join("")
    : "";
  return { closes, rest: left.slice(0, left.length - opens.length), opens };
}

/** The pieces with the words that follow one another as one, since a sign can be in the second ones. */
function withWordsJoined(pieces: readonly TextPiece[]): readonly TextPiece[] {
  const joined: TextPiece[] = [];
  for (const piece of pieces) {
    const last = joined.at(-1);
    if (piece.kind === "words" && last?.kind === "words") {
      joined[joined.length - 1] = { kind: "words", text: last.text + piece.text };
    } else if (piece.kind === "value" || piece.text !== "") {
      joined.push(piece);
    }
  }
  return joined;
}

/** The parts of a line, where each value has the signs that touch it. */
export function valueSigns(pieces: readonly TextPiece[]): readonly SignedPiece[] {
  const line = withWordsJoined(pieces);
  // What is beside words, now that they are joined, is a value.
  const shares = line.map((piece, at) =>
    piece.kind === "words" ? shareOut(piece.text, at > 0, at < line.length - 1) : undefined,
  );
  return line
    .map((piece, at): SignedPiece => {
      const own = shares[at];
      return piece.kind === "words"
        ? { kind: "words", text: own?.rest ?? "" }
        : { ...piece, before: shares[at - 1]?.opens ?? "", after: shares[at + 1]?.closes ?? "" };
    })
    .filter((piece) => piece.kind === "value" || piece.text !== "");
}
