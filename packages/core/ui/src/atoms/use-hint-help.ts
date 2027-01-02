// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { nextTick, onScopeDispose, type Ref, readonly, shallowRef } from "vue";

import { fitHint, type HintKind } from "./hint-fit.ts";

export interface HintHelp {
  readonly open: Readonly<Ref<boolean>>;
  readonly toggle: () => void;
  readonly entered: (event: PointerEvent) => void;
  readonly gone: (event: PointerEvent) => void;
  /** Closes it when the focus goes out of the element that holds the button and what it opened. */
  readonly left: (event: FocusEvent) => void;
  readonly keyed: (event: KeyboardEvent) => void;
  /** Keeps it open as a press does, once the focus is inside what was opened. */
  readonly used: () => void;
}

/** How long a pointer rests before it opens, and how long it is gone before it closes. */
const OPENS_AFTER = 120;
const CLOSES_AFTER = 300;

/** How far an arrow moves what the button opened, in px. */
const STEP = 40;

const STEPS: ReadonlyMap<string, number> = new Map([
  ["ArrowUp", -STEP],
  ["ArrowDown", STEP],
]);

/** Closes the one that is open, so that there is never a second one. */
let closeOpen: (() => void) | undefined;

interface Shown {
  readonly open: Ref<boolean>;
  /** True once a press asked for it: then a pointer that leaves does not close it. */
  pinned: boolean;
  readonly show: (pinned: boolean) => void;
  readonly close: () => void;
  /** Does something later, in place of what was waiting. */
  readonly later: (act: () => void, after: number) => void;
  readonly stop: () => void;
}

const useShown = (
  button: Readonly<Ref<HTMLElement | null>>,
  box: Readonly<Ref<HTMLElement | null>>,
  kind: () => HintKind,
): Shown => {
  const open = shallowRef(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  const stop = (): void => clearTimeout(timer);
  const measure = (): void => {
    if (box.value !== null && button.value !== null) {
      fitHint(box.value, button.value, kind());
    }
  };
  /** Escape also closes one that a pointer opened while the focus is somewhere else. */
  const escaped = (event: KeyboardEvent): void => {
    const holdsFocus = button.value?.parentElement?.contains(document.activeElement) === true;
    if (event.key === "Escape" && !holdsFocus) {
      event.preventDefault();
      event.stopPropagation();
      shown.close();
    }
  };
  /** What another one that opens calls: who uses the keyboard keeps the place. */
  const giveWay = (): void => {
    if (box.value?.contains(document.activeElement) === true) {
      button.value?.focus({ preventScroll: true });
    }
    shown.close();
  };
  const shown: Shown = {
    open,
    pinned: false,
    stop,
    later: (act, after) => {
      stop();
      timer = setTimeout(act, after);
    },
    close: () => {
      stop();
      open.value = false;
      shown.pinned = false;
      window.removeEventListener("resize", measure);
      window.removeEventListener("keydown", escaped, true);
    },
    show: (pinned) => {
      if (closeOpen !== giveWay) {
        closeOpen?.();
      }
      closeOpen = giveWay;
      shown.pinned = pinned;
      open.value = true;
      window.addEventListener("resize", measure);
      window.addEventListener("keydown", escaped, true);
      void nextTick(measure);
    },
  };
  onScopeDispose(shown.close);
  return shown;
};

/** What the keys do with an open one: Escape closes it, and the arrows scroll it. */
const keysOf =
  (
    shown: Shown,
    button: Readonly<Ref<HTMLElement | null>>,
    box: Readonly<Ref<HTMLElement | null>>,
  ): HintHelp["keyed"] =>
  (event) => {
    const step = STEPS.get(event.key);
    if (!shown.open.value || (step === undefined && event.key !== "Escape")) {
      return;
    }
    event.preventDefault();
    if (step !== undefined) {
      box.value?.scrollBy({ top: step });
      return;
    }
    // It goes no further, so that what is around the field stays open.
    event.stopPropagation();
    // The button was in sight when it was used, so the page does not move for it.
    button.value?.focus({ preventScroll: true });
    shown.close();
  };

/** The state of what a button opens over the page: whether it is open, and what closes it. */
export const useHintHelp: (
  button: Readonly<Ref<HTMLElement | null>>,
  box: Readonly<Ref<HTMLElement | null>>,
  kind: () => HintKind,
) => HintHelp = (button, box, kind) => {
  const shown = useShown(button, box, kind);
  const { open } = shown;

  return {
    open: readonly(open),
    toggle: () => {
      // A press from a script or in WebKit gives no focus by itself, and the help closes when the
      // focus leaves.
      button.value?.focus({ preventScroll: true });
      shown.stop();
      if (!open.value) {
        shown.show(true);
      } else if (shown.pinned) {
        shown.close();
      } else {
        shown.pinned = true;
      }
    },
    // A finger and a pen only press.
    entered: ({ pointerType }) => {
      if (pointerType !== "mouse") {
        return;
      }
      shown.stop();
      if (!open.value) {
        shown.later(() => shown.show(false), OPENS_AFTER);
      }
    },
    gone: ({ pointerType }) => {
      if (pointerType !== "mouse") {
        return;
      }
      shown.stop();
      if (open.value && !shown.pinned) {
        shown.later(shown.close, CLOSES_AFTER);
      }
    },
    left: ({ currentTarget, relatedTarget: next }) => {
      const inside =
        currentTarget instanceof Node && next instanceof Node && currentTarget.contains(next);
      if (!inside) {
        shown.close();
      }
    },
    keyed: keysOf(shown, button, box),
    used: () => {
      shown.stop();
      shown.pinned = true;
    },
  };
};
