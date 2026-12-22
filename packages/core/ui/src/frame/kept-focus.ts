// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { nextTick, type Ref, watch } from "vue";

export interface KeptFocusOptions {
  readonly sidebar: Readonly<Ref<HTMLElement | null>>;
  readonly collapsed: Readonly<Ref<boolean>>;
  readonly narrow: Readonly<Ref<boolean>>;
}

const currentOrFirstItem = (sidebar: Element): Element | null =>
  sidebar.querySelector('a[aria-current="page"]') ?? sidebar.querySelector("a");

/** Where the focus goes once the sidebar is drawn again, if the control that had it is gone. */
const heirOf = (lost: Element, sidebar: Element, collapsed: boolean): Element | null => {
  if (!lost.isConnected) {
    return currentOrFirstItem(sidebar);
  }
  const group = lost.closest("details");
  if (group === null) {
    return null;
  }
  if (lost.matches("summary")) {
    // A group with no items has no title once collapsed, and no item of its own either.
    return collapsed ? (group.querySelector("a") ?? currentOrFirstItem(sidebar)) : null;
  }
  return group.open ? null : group.querySelector("summary");
};

/** Keeps the keyboard focus when a change of the sidebar hides or removes the focused control. */
export const useKeptFocus = ({ sidebar, collapsed, narrow }: KeptFocusOptions): void => {
  // Runs before the change is drawn, while the focus is still where it was.
  watch([collapsed, narrow], () => {
    const root = sidebar.value;
    const focused = document.activeElement;
    if (root === null || focused === null || !root.contains(focused)) {
      return;
    }
    void nextTick(() => {
      const heir = heirOf(focused, root, collapsed.value);
      if (heir instanceof HTMLElement) {
        heir.focus();
      }
    });
  });
};
