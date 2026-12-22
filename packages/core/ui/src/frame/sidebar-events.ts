// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { computed, type Ref, watch } from "vue";

import { type Tooltip, type TooltipOwner, useNameTooltip } from "./name-tooltip.ts";
import type { SidebarGroup } from "./sidebar-groups.ts";

type ElementRef = Readonly<Ref<HTMLElement | null>>;

export type ControlName = Pick<TooltipOwner, "label" | "kind">;

export interface SidebarNamesOptions {
  readonly sidebar: ElementRef;
  readonly list: ElementRef;
  readonly button: ElementRef;
  readonly collapsed: Readonly<Ref<boolean>>;
  readonly narrow: Readonly<Ref<boolean>>;
  readonly groups: Readonly<Ref<readonly SidebarGroup[]>>;
}

export interface PlacedName {
  readonly label: string;
  readonly top: number;
  readonly ofItem: boolean;
}

export interface SidebarNames {
  readonly placed: Readonly<Ref<PlacedName | undefined>>;
  enter(event: Event, name: ControlName): void;
  leave(event: PointerEvent): void;
  leaveTooltip(event: PointerEvent): void;
  focus(event: Event, name: ControlName): void;
  blur(): void;
  press(): void;
  moved(): void;
}

const middleOf = (element: Element): number => {
  const { top, height } = element.getBoundingClientRect();
  return top + height / 2;
};

const isInBox = (element: Element, box: Element): boolean => {
  const { top, bottom } = box.getBoundingClientRect();
  const middle = middleOf(element);
  return middle >= top && middle <= bottom;
};

const isInTooltip = (target: EventTarget | null): boolean =>
  target instanceof Element && target.closest("[data-tooltip]") !== null;

/** A name goes nowhere if its control is gone, or is an item that the list has scrolled away. */
const placedIn = (shown: Tooltip | undefined, box: Element | null): PlacedName | undefined => {
  if (shown?.element?.isConnected !== true) {
    return undefined;
  }
  const { label, top, element } = shown;
  const ofItem = box?.contains(element) === true;
  const outOfSight = box !== null && ofItem && !isInBox(element, box);
  return outOfSight ? undefined : { label, top, ofItem };
};

/** What the controls of the sidebar tell the tooltip, and where its name goes. */
export const useSidebarNames = (options: SidebarNamesOptions): SidebarNames => {
  const { sidebar, list, button, collapsed, narrow, groups } = options;
  const tooltip = useNameTooltip({ collapsed, keys: () => document });
  let hovered: Element | undefined;

  const ownerOf = (element: Element, name: ControlName): TooltipOwner => ({
    ...name,
    element,
    centre: () => middleOf(element) - (sidebar.value?.getBoundingClientRect().top ?? 0),
  });
  const placed = computed(() => placedIn(tooltip.shown.value, list.value));

  watch(narrow, (isNarrow) => {
    // The button goes away with the window narrow, and its name with it.
    if (isNarrow && (document.activeElement === button.value || placed.value?.ofItem === false)) {
      tooltip.press();
    }
  });
  // The controls move when the sidebar changes: measure again once it is drawn.
  watch(collapsed, () => tooltip.moved(), { flush: "post" });
  watch(groups, () => tooltip.moved(), { deep: true, flush: "post" });

  return {
    placed,
    enter: (event, name) => {
      if (event.currentTarget instanceof Element) {
        hovered = event.currentTarget;
        tooltip.enter(ownerOf(hovered, name));
      }
    },
    leave: (event) => {
      if (!isInTooltip(event.relatedTarget)) {
        tooltip.leave();
      }
    },
    leaveTooltip: (event) => {
      const back = event.relatedTarget;
      if (!(back instanceof Node && hovered?.contains(back) === true)) {
        tooltip.leave();
      }
    },
    focus: (event, name) => {
      // A click focuses a control too, and its name would stay behind.
      const element = event.currentTarget;
      if (element instanceof Element && element.matches(":focus-visible")) {
        tooltip.focus(ownerOf(element, name));
      }
    },
    blur: () => tooltip.blur(),
    press: () => tooltip.press(),
    moved: () => tooltip.moved(),
  };
};

export const isOpenNow = (event: Event): boolean =>
  event.target instanceof HTMLDetailsElement && event.target.open;
