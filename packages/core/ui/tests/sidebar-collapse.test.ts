// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { getEventListeners } from "node:events";

import { afterEach, expect, test, vi } from "vite-plus/test";
import { nextTick } from "vue";

import {
  type SidebarCollapse,
  useSidebarCollapse,
  windowWidthQuery,
} from "../src/frame/sidebar-collapse.ts";
import { inComponent } from "./component-scope.ts";
import { openWindow } from "./window-width.ts";

const openSidebar = (): SidebarCollapse =>
  inComponent(() => useSidebarCollapse(windowWidthQuery())).made;

/** A narrow sidebar has no button. */
const stateOf = ({ collapsed, narrow }: SidebarCollapse) => ({
  collapsed: collapsed.value,
  button: !narrow.value,
});

afterEach(() => {
  vi.unstubAllGlobals();
});

test("Default window", () => {
  openWindow(800);

  const sidebar = openSidebar();

  expect(sidebar.collapsed.value).toBe(false);
});

test("Either side of the limit", async () => {
  const page = openWindow(728);
  const sidebar = openSidebar();
  const at728 = stateOf(sidebar);

  page.resize(727);
  await nextTick();
  const at727 = stateOf(sidebar);
  sidebar.toggle();
  page.resize(728);
  await nextTick();
  const wideAgain = stateOf(sidebar);

  expect({ asked: page.asked, at728, at727, wideAgain }).toEqual({
    asked: ["(width < 728px)"],
    at728: { collapsed: false, button: true },
    at727: { collapsed: true, button: false },
    wideAgain: { collapsed: false, button: true },
  });
});

test("Choice comes back with the width", async () => {
  const narrowedAndWidened = async (collapsesByHand: boolean) => {
    const page = openWindow(800);
    const sidebar = openSidebar();
    if (collapsesByHand) {
      sidebar.toggle();
    }
    page.resize(640);
    await nextTick();
    const at640 = sidebar.collapsed.value;
    page.resize(800);
    await nextTick();
    return { at640, at800: sidebar.collapsed.value };
  };

  const first = await narrowedAndWidened(true);
  const second = await narrowedAndWidened(false);

  expect({ first, second }).toEqual({
    first: { at640: true, at800: true },
    second: { at640: true, at800: false },
  });
});

test("No listener for the width outlives its component", () => {
  openWindow(800);
  const query = windowWidthQuery();
  const listens = () => getEventListeners(query, "change").length > 0;

  const { remove } = inComponent(() => useSidebarCollapse(query));
  const whileThere = listens();
  remove();

  expect({ whileThere, afterwards: listens() }).toEqual({ whileThere: true, afterwards: false });
});
