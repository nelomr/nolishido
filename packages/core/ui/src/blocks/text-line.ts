// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { ShownValue } from "../atoms/shown-value.ts";

/** A part of a line: words, or a value. */
export type TextPiece =
  | { readonly kind: "words"; readonly text: string }
  | ({ readonly kind: "value" } & ShownValue);

/** A line of a block of text. A note holds words of the app. */
export type TextLine =
  | { readonly kind: "sentence" | "item"; readonly pieces: readonly TextPiece[] }
  | { readonly kind: "note"; readonly text: string };
