// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** How much a notice asks of who reads it: to know, to watch out, or to act on something wrong. */
export type NoticeTone = "neutral" | "warning" | "error";

/** The sign of each tone on a grid of 12 by 12: a disc, a triangle and a diamond. */
export const NOTICE_SIGNS: Readonly<Record<NoticeTone, string>> = {
  neutral: "M6 0.8A5.2 5.2 0 1 1 6 11.2 5.2 5.2 0 0 1 6 0.8Z",
  warning: "M6 1 11.2 10.5H.8Z",
  error: "M6 0.6 11.4 6 6 11.4 0.6 6Z",
};

/** The live region a notice is drawn in; with nothing to say it has none. */
export const placeOf = (
  tone: NoticeTone,
  title: string | undefined,
  text: string | undefined,
  holds: boolean,
): "alert" | "status" | undefined => {
  if ((title ?? "") === "" && (text ?? "") === "" && !holds) {
    return undefined;
  }
  return tone === "error" ? "alert" : "status";
};
