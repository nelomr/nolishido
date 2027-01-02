// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { ShownValue } from "../atoms/shown-value.ts";
import type { TextPiece } from "./text-line.ts";

/** A part of a line as it is drawn: words, or a value with the signs that touch it. */
export type SignedPiece =
  | { readonly kind: "words"; readonly text: string }
  | ({ readonly kind: "value"; readonly before: string; readonly after: string } & ShownValue);

/** The signs of one side of a value. */
interface SideSigns {
  readonly always: RegExp;
  /** Those that are a sign only when what is at their other side is no letter nor digit. */
  readonly apart: RegExp;
}

/**
 * What ends a part of a sentence or closes. The signs of ASCII, a run of them as one, are also inside a
 * figure, an hour or an address. Those of a script with no spaces always have a letter after them, so
 * they ask nothing.
 */
const CLOSES: SideSigns = {
  always: /^(?![.,:;!?])[\p{Terminal_Punctuation}\p{Pe}\u2026]$/u,
  apart: /^(?:[.,:;!?]+|[\p{Pi}\p{Pf}"'])$/u,
};

/** What opens: a bracket, and the inverted marks of Spanish. */
const OPENS: SideSigns = {
  always: /^[\p{Ps}\u00BF\u00A1]$/u,
  // The same quote opens in one language and closes in another, and an apostrophe is of its word.
  apart: /^[\p{Pi}\p{Pf}"']$/u,
};

/** With the marks, which are part of the letter that they are on. */
const LETTER_OR_DIGIT = /^[\p{L}\p{M}\p{N}]$/u;

/** The characters of a text, where a run of the signs of ASCII is one, so that it is never parted. */
function marksOf(text: string): readonly string[] {
  return text.match(/[.,:;!?]+|./gsu) ?? [];
}

/** The signs that touch a value at one side, from the nearest one. */
function signsFrom(
  nearestFirst: readonly string[],
  { always, apart }: SideSigns,
): readonly string[] {
  const end = nearestFirst.findIndex(
    (character, at) =>
      !always.test(character) &&
      !(apart.test(character) && !LETTER_OR_DIGIT.test(nearestFirst[at + 1] ?? "")),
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
  const closes = hasBefore ? signsFrom(marksOf(text), CLOSES).join("") : "";
  const left = text.slice(closes.length);
  const opens = hasAfter ? signsFrom(marksOf(left).toReversed(), OPENS).toReversed().join("") : "";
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
