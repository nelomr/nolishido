// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { type Ref, onBeforeUnmount } from "vue";

/** Keeps the keyboard focus in the content when a notice that holds it goes away. */
export const useFocusHandover = (notice: Readonly<Ref<HTMLElement | null>>): void => {
  onBeforeUnmount(() => {
    const element = notice.value;
    // The `main` of a frame takes the focus; with none around the notice, nothing happens.
    if (element?.contains(document.activeElement) === true) {
      element.closest("main")?.focus({ preventScroll: true });
    }
  });
};
