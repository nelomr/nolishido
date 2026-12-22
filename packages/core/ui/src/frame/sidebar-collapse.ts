// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { computed, onScopeDispose, readonly, type Ref, shallowRef } from "vue";

export type WidthQuery = Pick<
  MediaQueryList,
  "matches" | "addEventListener" | "removeEventListener"
>;

export interface SidebarCollapse {
  readonly narrow: Readonly<Ref<boolean>>;
  readonly collapsed: Readonly<Ref<boolean>>;
  toggle(): void;
}

export const windowWidthQuery = (): MediaQueryList => matchMedia("(width < 728px)");

/** The sidebar is collapsed in a narrow window and, in a wide one, when the user asks for it. */
export const useSidebarCollapse = (query: WidthQuery): SidebarCollapse => {
  const narrow = shallowRef(query.matches);
  const byHand = shallowRef(false);
  const read = (): void => {
    narrow.value = query.matches;
  };
  query.addEventListener("change", read);
  onScopeDispose(() => query.removeEventListener("change", read));

  return {
    narrow: readonly(narrow),
    collapsed: computed(() => narrow.value || byHand.value),
    toggle: () => {
      if (!narrow.value) {
        byHand.value = !byHand.value;
      }
    },
  };
};
