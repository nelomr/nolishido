// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { computed, type Ref, shallowRef, watch, watchEffect } from "vue";

export interface TooltipOwner {
  readonly label: string;
  readonly kind: "item" | "button";
  /** The control in the page. It is handed on with the name and never read here. */
  readonly element?: Element;
  centre(): number;
}

export interface Tooltip {
  readonly label: string;
  readonly top: number;
  readonly element?: Element | undefined;
}

export interface NameTooltip {
  readonly shown: Readonly<Ref<Tooltip | undefined>>;
  enter(owner: TooltipOwner): void;
  leave(): void;
  focus(owner: TooltipOwner): void;
  blur(): void;
  press(): void;
  moved(): void;
}

export interface NameTooltipOptions {
  readonly collapsed: Readonly<Ref<boolean>>;
  readonly keys: () => EventTarget;
}

const isEscape = (event: Event): boolean => "key" in event && event.key === "Escape";

/** Listens on `keys()` for Escape, only while something is shown. */
const useEscape = (shown: () => boolean, keys: () => EventTarget, dismiss: () => void): void => {
  watch(shown, (visible, _wasVisible, onCleanup) => {
    if (!visible) {
      return;
    }
    const target = keys();
    const listen = (event: Event): void => {
      if (isEscape(event)) {
        dismiss();
      }
    };
    target.addEventListener("keydown", listen);
    onCleanup(() => target.removeEventListener("keydown", listen));
  });
};

/**
 * One name at a time: that of the control under the pointer, or else that of the focused one. The
 * names of the items are for a collapsed sidebar only; the button has one in both states.
 */
export const useNameTooltip = ({ collapsed, keys }: NameTooltipOptions): NameTooltip => {
  const hovered = shallowRef<TooltipOwner>();
  const focused = shallowRef<TooltipOwner>();
  const moves = shallowRef(0);
  const named = (owner: TooltipOwner | undefined): owner is TooltipOwner =>
    owner !== undefined && (collapsed.value || owner.kind === "button");

  const shown = computed<Tooltip | undefined>(() => {
    // Read so that a move measures the centre again.
    const owner = moves.value >= 0 ? [hovered.value, focused.value].find(named) : undefined;
    return owner && { label: owner.label, top: owner.centre(), element: owner.element };
  });
  const press = (): void => {
    hovered.value = undefined;
    focused.value = undefined;
  };
  useEscape(() => shown.value !== undefined, keys, press);

  return {
    shown,
    enter: (owner) => (hovered.value = owner),
    leave: () => (hovered.value = undefined),
    focus: (owner) => (focused.value = owner),
    blur: () => (focused.value = undefined),
    press,
    moved: () => (moves.value += 1),
  };
};

/** Writes the height of the tooltip as a property: the policy of the apps refuses a `style` attribute. */
export const useTooltipTop = (
  element: Readonly<Ref<HTMLElement | null>>,
  top: () => number,
): void => {
  watchEffect(() => element.value?.style.setProperty("--tooltip-top", `${top()}px`), {
    flush: "post",
  });
};
