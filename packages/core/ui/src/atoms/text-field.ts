// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** The value of `aria-describedby` for the texts that are there; none gives no attribute. */
export const describedBy = (ids: readonly (string | undefined)[]): string | undefined => {
  const present = ids.filter((id) => id !== undefined);
  return present.length === 0 ? undefined : present.join(" ");
};

/** What is in the `input` or `textarea` that sent the event; any other element gives an empty text. */
export const typedText = (event: Event): string =>
  event.target instanceof HTMLInputElement || event.target instanceof HTMLTextAreaElement
    ? event.target.value
    : "";

/** The attributes of a field, with the element on the screen that names it, when there is one. */
export const namedBy = (
  attributes: Readonly<Record<string, unknown>>,
  labelledBy: string | undefined,
): Readonly<Record<string, unknown>> =>
  (labelledBy ?? "") === "" ? attributes : { ...attributes, "aria-labelledby": labelledBy };
