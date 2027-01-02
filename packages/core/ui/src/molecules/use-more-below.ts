// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { onBeforeUnmount, onMounted, type Ref, readonly, shallowRef } from "vue";

import { hasMoreBelow } from "./more-below.ts";

export interface MoreBelow {
  readonly left: Readonly<Ref<boolean>>;
  /** Brings the next part of the page: half a window. */
  readonly goOn: () => void;
}

/** Whether the page that scrolls with the window goes on, looked at again whenever that can change. */
export const useMoreBelow: () => MoreBelow = () => {
  const left = shallowRef(false);
  const look = (): void => {
    const { clientHeight, scrollHeight } = document.documentElement;
    const measures = { scrolled: window.scrollY, windowHeight: clientHeight };
    left.value = hasMoreBelow({ ...measures, pageHeight: scrollHeight });
  };

  let sizes: ResizeObserver | undefined;
  onMounted(() => {
    // It tells the size of each one once it is watched, which is the first look.
    sizes = new ResizeObserver(look);
    sizes.observe(document.documentElement);
    sizes.observe(document.body);
    window.addEventListener("scroll", look, { passive: true });
    window.addEventListener("resize", look);
  });
  onBeforeUnmount(() => {
    sizes?.disconnect();
    window.removeEventListener("scroll", look);
    window.removeEventListener("resize", look);
  });

  return {
    left: readonly(left),
    goOn: () => {
      const still = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
      const top = document.documentElement.clientHeight / 2;
      window.scrollBy({ top, behavior: still ? "instant" : "smooth" });
    },
  };
};
