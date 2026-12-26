// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { onBeforeUnmount, onMounted, type Ref, shallowRef } from "vue";

/**
 * Whether what an element holds is wider than the element, measured when it is drawn and again each
 * time that the element or what it holds changes its size.
 */
export function useWiderThanPlace(
  place: Readonly<Ref<HTMLElement | null>>,
  content: Readonly<Ref<HTMLElement | null>>,
): Readonly<Ref<boolean>> {
  const wider = shallowRef(false);
  let observer: ResizeObserver | undefined;

  onMounted(() => {
    observer = new ResizeObserver(() => {
      const element = place.value;
      wider.value = element !== null && element.scrollWidth > element.clientWidth;
    });
    for (const element of [place.value, content.value]) {
      if (element !== null) {
        observer.observe(element);
      }
    }
  });
  onBeforeUnmount(() => observer?.disconnect());

  return wider;
}
