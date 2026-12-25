// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { type Ref, computed, readonly, shallowRef, watch } from "vue";

import type { SelectOption } from "./choice-option.ts";
import {
  CLOSED,
  kept,
  opened,
  picked,
  pressed,
  type SelectList,
  type SelectStep,
} from "./select-keys.ts";

export interface SelectSource {
  readonly options: () => readonly SelectOption[];
  /** The id given by the app. */
  readonly chosen: () => string;
  /** Tells the app. */
  readonly choose: (id: string) => void;
  /** By default `() => performance.now()`. */
  readonly now?: (() => number) | undefined;
}

export interface SelectInUse {
  readonly open: Readonly<Ref<boolean>>;
  readonly active: Readonly<Ref<number>>;
  readonly byKeys: Readonly<Ref<boolean>>;
  readonly press: (event: KeyboardEvent) => void;
  readonly toggle: () => void;
  readonly leave: () => void;
  readonly pick: (index: number) => void;
  readonly point: (index: number) => void;
}

/** The state of a select: what is open, what the keys or the pointer point at, and what is typed. */
export const useSelect: (source: SelectSource) => SelectInUse = ({
  options,
  chosen,
  choose,
  now = () => performance.now(),
}) => {
  const state = shallowRef(CLOSED);
  const byKeys = shallowRef(false);
  const ids = (): string[] => options().map(({ id }) => id);
  const list = (): SelectList => ({ options: options(), chosen: ids().indexOf(chosen()) });
  watch(ids, (after, before) => {
    state.value = kept(state.value, before, after, after.indexOf(chosen()));
  });

  /** The list closes, and then the app is told. */
  const apply = (step: SelectStep): void => {
    state.value = step.state;
    const option = step.choose === undefined ? undefined : options()[step.choose];
    if (option !== undefined) {
      choose(option.id);
    }
  };

  return {
    open: computed(() => state.value.open),
    active: computed(() => state.value.active),
    byKeys: readonly(byKeys),
    press: (event) => {
      const { key, altKey, ctrlKey, metaKey, repeat, isComposing } = event;
      const sent = { key, altKey, ctrlKey, metaKey, repeat, isComposing, at: now() };
      const step = pressed(state.value, sent, list());
      if (step.taken) {
        event.preventDefault();
        byKeys.value = true;
      }
      apply(step);
    },
    toggle: () => {
      byKeys.value = false;
      state.value = state.value.open ? CLOSED : opened(list());
    },
    leave: () => {
      state.value = CLOSED;
    },
    pick: (index) => {
      byKeys.value = false;
      apply(picked(state.value, index, list()));
    },
    point: (index) => {
      if (state.value.open) {
        byKeys.value = false;
        state.value = { ...state.value, active: index };
      }
    },
  };
};
