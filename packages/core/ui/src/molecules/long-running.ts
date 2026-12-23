// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { type Ref, readonly, ref, watch } from "vue";

export const LOADING_TEXT_DELAY_MS = 500;

/** True once `running` has been true for `delay` ms without a break. */
export const useLongRunning = (
  running: Readonly<Ref<boolean>>,
  delay: number,
): Readonly<Ref<boolean>> => {
  const long = ref(false);
  watch(
    running,
    (runs, _ran, onCleanup) => {
      long.value = false;
      if (!runs) {
        return;
      }
      const timer = setTimeout(() => {
        long.value = true;
      }, delay);
      onCleanup(() => clearTimeout(timer));
    },
    { immediate: true },
  );
  return readonly(long);
};
