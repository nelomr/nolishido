// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { nextTick, onScopeDispose, type Ref, readonly, shallowRef } from "vue";

import { placeHint } from "./hint-place.ts";

export interface HintHelp {
  readonly open: Readonly<Ref<boolean>>;
  readonly under: Readonly<Ref<boolean>>;
  readonly toggle: () => void;
  /** Closes it when the focus goes out of the element that holds the button and what it opened. */
  readonly left: (event: FocusEvent) => void;
  readonly keyed: (event: KeyboardEvent) => void;
}

/** How far an arrow moves what the button opened, in px. */
const STEP = 40;

const STEPS: ReadonlyMap<string, number> = new Map([
  ["ArrowUp", -STEP],
  ["ArrowDown", STEP],
]);

/**
 * Writes the room of the help on it, and tells whether it goes under the name. What it goes by is the
 * element that holds its place.
 */
const measured = (box: HTMLElement): boolean => {
  const name = box.offsetParent;
  if (name === null) {
    return false;
  }
  box.style.removeProperty("--hint-room");
  const { top, bottom } = name.getBoundingClientRect();
  const windowHeight = document.documentElement.clientHeight;
  const { under, room } = placeHint({ top, bottom, windowHeight, wanted: box.offsetHeight });
  box.style.setProperty("--hint-room", `${room}px`);
  return under;
};

/** The state of the help of a field: whether it is open, where it goes, and what closes it. */
export const useHintHelp: (
  button: Readonly<Ref<HTMLElement | null>>,
  box: Readonly<Ref<HTMLElement | null>>,
) => HintHelp = (button, box) => {
  const open = shallowRef(false);
  const under = shallowRef(false);

  const measure = (): void => {
    under.value = box.value !== null && measured(box.value);
  };

  const close = (): void => {
    open.value = false;
    window.removeEventListener("resize", measure);
  };
  onScopeDispose(close);

  const show = (): void => {
    open.value = true;
    window.addEventListener("resize", measure);
    void nextTick(measure);
  };

  const keyed = (event: KeyboardEvent): void => {
    const step = STEPS.get(event.key);
    if (!open.value || (step === undefined && event.key !== "Escape")) {
      return;
    }
    event.preventDefault();
    if (step !== undefined) {
      box.value?.scrollBy({ top: step });
      return;
    }
    // It goes no further, so that what is around the field stays open.
    event.stopPropagation();
    button.value?.focus();
    close();
  };

  return {
    open: readonly(open),
    under: readonly(under),
    toggle: () => {
      // A press from a script or in WebKit gives no focus by itself, and the help closes when the
      // focus leaves.
      button.value?.focus();
      if (open.value) {
        close();
      } else {
        show();
      }
    },
    left: ({ currentTarget, relatedTarget: next }) => {
      const inside =
        currentTarget instanceof Node && next instanceof Node && currentTarget.contains(next);
      if (!inside) {
        close();
      }
    },
    keyed,
  };
};
