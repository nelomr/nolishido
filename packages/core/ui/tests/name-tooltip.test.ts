// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { getEventListeners } from "node:events";

import { expect, test } from "vite-plus/test";
import { nextTick, shallowRef } from "vue";

import { type NameTooltip, type TooltipOwner, useNameTooltip } from "../src/frame/name-tooltip.ts";
import { inComponent } from "./component-scope.ts";

const ITEM: TooltipOwner = { label: "About", kind: "item", centre: () => 96 };
const BUTTON: TooltipOwner = {
  label: "Toggle sidebar",
  kind: "button",
  centre: () => 32,
};

const ITEM_NAME = { label: "About", top: 96 };
const BUTTON_NAME = { label: "Toggle sidebar", top: 32 };

const openTooltip = (collapsed: boolean) => {
  const keys = new EventTarget();
  const { made: tooltip, remove } = inComponent(() =>
    useNameTooltip({ collapsed: shallowRef(collapsed), keys: () => keys }),
  );
  return { tooltip, keys, remove };
};

/** What the tooltip shows once the page has taken in what happened. */
const after = async (tooltip: NameTooltip, happens: () => void) => {
  happens();
  await nextTick();
  return tooltip.shown.value;
};

const pressEscape = (keys: EventTarget): void => {
  keys.dispatchEvent(Object.assign(new Event("keydown"), { key: "Escape" }));
};

test("Tooltip by pointer and by keyboard", async () => {
  const { tooltip } = openTooltip(true);

  const seen = [
    await after(tooltip, () => tooltip.enter(ITEM)),
    await after(tooltip, () => tooltip.leave()),
    await after(tooltip, () => tooltip.focus(ITEM)),
    await after(tooltip, () => tooltip.blur()),
  ];

  expect(seen).toEqual([ITEM_NAME, undefined, ITEM_NAME, undefined]);
});

test("Name of the button", async () => {
  const namesOfTheButton = async (collapsed: boolean) => {
    const { tooltip, keys } = openTooltip(collapsed);
    return [
      await after(tooltip, () => tooltip.enter(BUTTON)),
      await after(tooltip, () => tooltip.leave()),
      await after(tooltip, () => tooltip.focus(BUTTON)),
      await after(tooltip, () => tooltip.blur()),
      await after(tooltip, () => tooltip.focus(BUTTON)),
      await after(tooltip, () => pressEscape(keys)),
    ];
  };
  const shownThenGone = [BUTTON_NAME, undefined, BUTTON_NAME, undefined, BUTTON_NAME, undefined];

  const expanded = await namesOfTheButton(false);
  const collapsed = await namesOfTheButton(true);

  expect({ expanded, collapsed }).toEqual({ expanded: shownThenGone, collapsed: shownThenGone });
});

test("Escape dismisses the tooltip", async () => {
  const dismissed = async (bringUp: (tooltip: NameTooltip) => void) => {
    const { tooltip, keys } = openTooltip(true);
    return [
      await after(tooltip, () => bringUp(tooltip)),
      await after(tooltip, () => pressEscape(keys)),
    ];
  };

  const byPointer = await dismissed((tooltip) => tooltip.enter(ITEM));
  const byFocus = await dismissed((tooltip) => tooltip.focus(ITEM));
  const byBoth = await dismissed((tooltip) => {
    tooltip.focus(ITEM);
    tooltip.enter(ITEM);
  });

  expect({ byPointer, byFocus, byBoth }).toEqual({
    byPointer: [ITEM_NAME, undefined],
    byFocus: [ITEM_NAME, undefined],
    byBoth: [ITEM_NAME, undefined],
  });
});

test("Tooltip follows an item that the list scrolls", async () => {
  const { tooltip } = openTooltip(true);
  let centre = 400;
  tooltip.focus({ ...ITEM, centre: () => centre });
  await nextTick();

  centre = 240;
  const shown = await after(tooltip, () => tooltip.moved());

  expect(shown).toEqual({ label: "About", top: 240 });
});

test("No tooltip for the items when expanded", async () => {
  const { tooltip } = openTooltip(false);

  const shown = await after(tooltip, () => tooltip.enter(ITEM));

  expect(shown).toBeUndefined();
});

test("No listener for Escape outlives its component", async () => {
  const { tooltip, keys, remove } = openTooltip(true);
  const listens = () => getEventListeners(keys, "keydown").length > 0;
  await after(tooltip, () => tooltip.focus(ITEM));

  const whileThere = listens();
  remove();

  expect({ whileThere, afterwards: listens() }).toEqual({ whileThere: true, afterwards: false });
});
