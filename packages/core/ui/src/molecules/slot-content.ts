// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { Comment, Fragment, isVNode, Text, type VNode } from "vue";

/**
 * Whether what a slot gives draws anything: a `v-if` that is false gives a comment, and a list with
 * nothing in it an empty fragment.
 */
export const drawsSomething = (nodes: readonly VNode[]): boolean =>
  nodes.some(({ type, children }) => {
    if (type === Comment) {
      return false;
    }
    if (type === Fragment) {
      return Array.isArray(children) && drawsSomething(children.filter((child) => isVNode(child)));
    }
    return type !== Text || (typeof children === "string" && children.trim() !== "");
  });
