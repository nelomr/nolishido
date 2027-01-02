<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { computed, nextTick, useId, useTemplateRef } from "vue";

import AppIcon from "../atoms/app-icon.vue";
import type { SelectOption } from "./choice-option.ts";
import SelectOptionRow from "./select-option.vue";
import { useListPlace } from "./use-list-place.ts";

// What an app gives goes to the control, which is what is used.
defineOptions({ inheritAttrs: false });
const props = defineProps<{
  modelValue: string;
  label: string;
  options: readonly SelectOption[];
  labelBeside?: boolean | undefined;
  open: boolean;
  active: number;
  byKeys: boolean;
}>();
const emit = defineEmits<{
  press: [event: KeyboardEvent];
  toggle: [];
  leave: [];
  pick: [index: number];
  point: [index: number];
}>();

const id = useId();
const nameId = `${id}-name`;
const listId = `${id}-list`;
const optionId = (index: number): string => `${id}-option-${index}`;
const chosen = computed(() => props.options.find((option) => option.id === props.modelValue));
const pointed = computed(() =>
  props.open && props.options[props.active] !== undefined ? optionId(props.active) : undefined,
);

const control = useTemplateRef<HTMLElement>("control");
const list = useTemplateRef<HTMLElement>("list");
const bringActive = (): void =>
  list.value?.children[props.active]?.scrollIntoView({ block: "nearest" });

// The option is brought after the list is placed, so that the page does not scroll to where the list
// was not to be.
const { over, atEnd } = useListPlace(control, list, {
  shows: () => props.options.map(({ label, note }) => `${label}\n${note ?? ""}`).join("\n"),
  placed: bringActive,
});

// A press from a script or a screen reader gives no focus by itself, and the list closes when the
// focus leaves.
const clicked = (): void => {
  control.value?.focus();
  emit("toggle");
};

const keyed = (event: KeyboardEvent): void => {
  emit("press", event);
  void nextTick(() => (props.byKeys ? bringActive() : undefined));
};
</script>

<template>
  <div class="select-field" :class="{ 'select-field--beside': labelBeside }">
    <!-- Not a `label`, which does not reach a `div`. -->
    <span :id="nameId" class="select-field__name" @click="control?.focus()">
      <bdi>{{ label }}</bdi>
    </span>
    <div class="select-field__box" :class="{ 'select-field__box--beside': labelBeside }">
      <div
        v-bind="$attrs"
        ref="control"
        class="select-field__control"
        :class="{
          'select-field__control--open': open,
          'select-field__control--off': options.length === 0,
        }"
        role="combobox"
        tabindex="0"
        :aria-expanded="open"
        :aria-controls="listId"
        :aria-labelledby="nameId"
        :aria-activedescendant="pointed"
        :aria-disabled="options.length === 0 ? 'true' : undefined"
        @keydown="keyed"
        @click="clicked"
        @blur="$emit('leave')"
      >
        <span class="select-field__value">
          <bdi :lang="chosen?.lang || undefined">{{ chosen?.label }}</bdi>
        </span>
        <AppIcon
          class="select-field__arrow"
          :class="{ 'select-field__arrow--open': open }"
          name="chevron-down"
          :size="16"
        />
      </div>
      <Transition name="select-field__list">
        <!-- A press on the list leaves the focus on the control. -->
        <div
          v-if="open"
          :id="listId"
          ref="list"
          class="select-field__list"
          :class="{ 'select-field__list--over': over, 'select-field__list--at-end': atEnd }"
          role="listbox"
          :aria-labelledby="nameId"
          @mousedown.prevent
        >
          <SelectOptionRow
            v-for="(option, index) in options"
            :key="option.id"
            :uid="optionId(index)"
            :option="option"
            :chosen="option.id === modelValue"
            :active="index === active"
            :ringed="byKeys && index === active"
            @pick="$emit('pick', index)"
            @point="$emit('point', index)"
          />
        </div>
      </Transition>
    </div>
  </div>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .select-field {
    /* The room of the list, written on it when it opens. */
    --list-room: 100vh;
    --list-side: 100vw;
    --arrow-ink: var(--color-ink-2);
    /* The way it comes from: its control. */
    --list-way: calc(var(--space-1) * -1);

    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    min-width: 0;
    max-width: 100%;
  }

  .select-field--beside {
    flex-direction: row;
    flex-wrap: wrap;
    /* A name that goes over by itself is as near its control as one that is always over. */
    gap: var(--space-1) var(--space-2);
    align-items: center;
  }

  .select-field__name {
    color: var(--color-ink-2);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
    overflow-wrap: anywhere;
  }

  .select-field__box {
    position: relative;
    min-width: 0;
  }

  .select-field__box--beside {
    flex: 1 1 var(--select-beside-min);
  }

  .select-field__control {
    display: flex;
    gap: var(--space-2);
    align-items: center;
    min-height: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-hair) solid var(--color-rule-strong);
    border-radius: var(--radius-control);
    background: var(--color-surface);
    color: var(--color-ink);
    font-size: var(--text-md);
    cursor: pointer;
    -webkit-user-select: none;
    user-select: none;
    transition: border-color var(--duration-state) var(--ease-state);
  }

  .select-field__control:hover {
    border-color: var(--color-ink-2);
  }

  .select-field__control:focus-visible {
    border-color: var(--color-accent);
    outline-offset: 0;
  }

  /* Also under the pointer. */
  .select-field__control--open,
  .select-field__control--open:hover {
    border-color: var(--color-accent);
  }

  /* After the other states, so that nothing makes it look usable. */
  .select-field__control--off,
  .select-field__control--off:hover {
    border-color: var(--color-rule);
    --arrow-ink: var(--color-ink-3);

    background: var(--color-ground);
    color: var(--color-ink-3);
    cursor: not-allowed;
  }

  .select-field__value {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .select-field__arrow {
    color: var(--arrow-ink);
    transition: transform var(--duration-state) var(--ease-state);
  }

  .select-field__arrow--open {
    transform: rotate(180deg);
  }

  .select-field__list {
    position: absolute;
    top: calc(100% + var(--space-1));
    left: 0;
    z-index: var(--layer-list);
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    grid-auto-rows: max-content;
    gap: var(--space-0-5);
    width: max-content;
    min-width: 100%;
    max-width: var(--list-side);
    max-height: min(var(--list-height), var(--list-room));
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: var(--space-1);
    border: var(--border-hair) solid var(--color-rule-strong);
    border-radius: var(--radius-control);
    /* A shade at an end says that the list goes on there. The first two layers move with the options
       and cover it where the list ends. */
    background:
      linear-gradient(var(--color-surface), var(--color-surface)) top / 100% var(--space-3)
        no-repeat local,
      linear-gradient(var(--color-surface), var(--color-surface)) bottom / 100% var(--space-3)
        no-repeat local,
      linear-gradient(to bottom, var(--color-rule), transparent) top / 100% var(--space-3) no-repeat
        scroll,
      linear-gradient(to top, var(--color-rule), transparent) bottom / 100% var(--space-3) no-repeat
        scroll,
      var(--color-surface);
    box-shadow: var(--elevation-2);
    color: var(--color-ink);
    font-size: var(--text-md);
  }

  .select-field__list--over {
    --list-way: var(--space-1);

    top: auto;
    bottom: calc(100% + var(--space-1));
  }

  .select-field__list--at-end {
    right: 0;
    left: auto;
  }

  .select-field__list-enter-active {
    transition:
      opacity var(--duration-state) var(--ease-state),
      transform var(--duration-state) var(--ease-state);
  }

  .select-field__list-leave-active {
    transition:
      opacity var(--duration-press) var(--ease-state),
      transform var(--duration-press) var(--ease-state);
    pointer-events: none;
  }

  .select-field__list-enter-from,
  .select-field__list-leave-to {
    opacity: 0;
    transform: translateY(var(--list-way));
  }

  /* Off as a native select is. */
  @media (forced-colors: active) {
    .select-field__control--off,
    .select-field__control--off:hover {
      border-color: GrayText;
      color: GrayText;
    }

    /* A drawing keeps the colour that is written for it, so it is given that of its control. */
    .select-field__arrow {
      color: inherit;
    }
  }
}
</style>
