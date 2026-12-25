<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { useTemplateRef } from "vue";

import AppIcon from "./app-icon.vue";
import { useHintHelp } from "./use-hint-help.ts";

// What it opens goes by the positioned element that holds this one.
defineProps<{
  /** The id of what the button opens, which also describes the field while it is closed. */
  boxId: string;
  /** The name of the button. */
  label: string;
  /** The ids of the texts that describe the button: the name of its field. */
  describedBy: string | undefined;
}>();
defineSlots<{ default?: () => unknown }>();

const button = useTemplateRef<HTMLButtonElement>("button");
const box = useTemplateRef<HTMLElement>("box");
const { open, under, toggle, left, keyed } = useHintHelp(button, box);
</script>

<template>
  <span class="hint-popover" @focusout="left" @keydown="keyed">
    <!-- A press does not take the focus from what has it: in some engines a button takes none. -->
    <button
      ref="button"
      class="hint-popover__button"
      type="button"
      :aria-label="label"
      :aria-describedby="describedBy"
      :aria-expanded="open"
      :aria-controls="boxId"
      @mousedown.prevent
      @click="toggle"
    >
      <AppIcon name="info" :size="16" />
    </button>
    <span
      :id="boxId"
      ref="box"
      class="hint-popover__box"
      :class="{ 'hint-popover__box--under': under }"
      tabindex="-1"
      :hidden="!open"
    >
      <slot />
    </span>
  </span>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .hint-popover {
    display: flex;
    flex: none;
  }

  /* Its edge is what forced colours show. */
  .hint-popover__button {
    display: grid;
    place-items: center;
    width: var(--target-min);
    height: var(--target-min);
    padding: 0;
    border: var(--border-hair) solid transparent;
    border-radius: var(--radius-control);
    background: transparent;
    /* The ring of the focus is inside, since the name of the field is right beside it. */
    outline-offset: calc(var(--focus-ring-width) * -1);
    color: var(--color-ink-3);
    cursor: pointer;
    transition:
      background-color var(--duration-state) var(--ease-state),
      color var(--duration-state) var(--ease-state);
  }

  .hint-popover__button:hover {
    background: var(--color-accent-tint);
    color: var(--color-accent);
  }

  .hint-popover__box {
    /* The most that there is room for, written on it when it opens. */
    --hint-room: 100vh;
    --hint-most: 20rem;

    position: absolute;
    bottom: calc(100% + var(--space-1));
    left: 0;
    z-index: var(--layer-list);
    width: max-content;
    max-width: min(var(--hint-most), 100%);
    max-height: var(--hint-room);
    overflow-y: auto;
    overscroll-behavior: contain;
    padding: var(--space-2) var(--space-3);
    /* An edge that takes no room, which forced colours show. */
    outline: var(--border-hair) solid transparent;
    outline-offset: calc(var(--border-hair) * -1);
    border-radius: var(--radius-control);
    background: var(--color-surface);
    box-shadow: var(--elevation-2);
    color: var(--color-ink);
    font-size: var(--text-sm);
    font-weight: var(--weight-regular);
    overflow-wrap: anywhere;
    text-align: start;
  }

  .hint-popover__box--under {
    top: calc(100% + var(--space-1));
    bottom: auto;
  }
}
</style>
