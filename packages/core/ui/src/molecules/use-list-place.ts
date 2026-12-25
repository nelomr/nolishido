// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { type Ref, nextTick, readonly, shallowRef, watch } from "vue";

import { placeAcross, placeDown } from "./select-place.ts";

export interface ListPlace {
  readonly over: Readonly<Ref<boolean>>;
  readonly atEnd: Readonly<Ref<boolean>>;
}

export interface ListHeld {
  /** What the list shows; a change of it can change how large the list wants to be. */
  readonly shows: () => string;
  /** Called each time the list has been placed, once it is drawn there. */
  readonly placed: () => void;
}

/** Writes the room of a list on it, as properties: its width first, since its height follows. */
const measured = (
  control: HTMLElement,
  list: HTMLElement,
): { readonly over: boolean; readonly atEnd: boolean } => {
  // Without the room of before, so that the list says how large it wants to be.
  list.style.removeProperty("--list-side");
  list.style.removeProperty("--list-room");
  const { top, bottom, left, right } = control.getBoundingClientRect();
  const { clientWidth, clientHeight } = document.documentElement;
  const wide = list.offsetWidth;
  const across = placeAcross({ left, right, windowWidth: clientWidth, wanted: wide });
  list.style.setProperty("--list-side", `${across.room}px`);
  const high = list.offsetHeight;
  const down = placeDown({ top, bottom, windowHeight: clientHeight, wanted: high });
  list.style.setProperty("--list-room", `${down.room}px`);
  return { over: down.over, atEnd: across.atEnd };
};

/** Where an open list goes: when it opens, and when its content or the window changes. */
export const useListPlace: (
  control: Readonly<Ref<HTMLElement | null>>,
  list: Readonly<Ref<HTMLElement | null>>,
  held: ListHeld,
) => ListPlace = (control, list, held) => {
  const over = shallowRef(false);
  const atEnd = shallowRef(false);
  const measure = (): void => {
    if (control.value === null || list.value === null) {
      return;
    }
    const place = measured(control.value, list.value);
    over.value = place.over;
    atEnd.value = place.atEnd;
    void nextTick(held.placed);
  };

  watch(
    () => list.value,
    (shown, _before, onCleanup) => {
      // A ref of a template is `null`, or not set, while there is no list.
      if (!shown) {
        return;
      }
      measure();
      window.addEventListener("resize", measure);
      onCleanup(() => window.removeEventListener("resize", measure));
    },
    { flush: "post" },
  );
  watch(held.shows, measure, { flush: "post" });
  return { over: readonly(over), atEnd: readonly(atEnd) };
};
