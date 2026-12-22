// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { shallowReactive } from "vue";

export interface GroupFolds {
  isOpen(groupId: string, collapsed: boolean): boolean;
  report(groupId: string, open: boolean, collapsed: boolean): void;
}

/**
 * Which groups the user folded. A collapsed sidebar shows every group open and keeps that choice.
 * A browser reports a change of a group late, so a report sets the state and never flips it.
 */
export const useGroupFolds = (): GroupFolds => {
  const folded = shallowReactive(new Set<string>());

  return {
    isOpen: (groupId, collapsed) => collapsed || !folded.has(groupId),
    report: (groupId, open, collapsed) => {
      if (collapsed) {
        return;
      }
      if (open) {
        folded.delete(groupId);
      } else {
        folded.add(groupId);
      }
    },
  };
};
