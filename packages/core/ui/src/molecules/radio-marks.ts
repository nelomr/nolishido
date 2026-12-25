// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/**
 * Marks the radio of the chosen option, and no other. A press marks a radio by itself, and nothing
 * draws it again when the app keeps its choice. `ids` are in the order of the radios.
 */
export const followChoice = (
  list: HTMLElement | null,
  ids: readonly string[],
  chosen: string,
): void => {
  list?.querySelectorAll<HTMLInputElement>('input[type="radio"]').forEach((radio, index) => {
    radio.checked = ids[index] === chosen;
  });
};
