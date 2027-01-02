<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { useTemplateRef } from "vue";

import AppIcon from "./app-icon.vue";
import { useHintHelp } from "./use-hint-help.ts";

// What it opens goes by the closest element marked as its anchor.
const props = defineProps<{
  /** The id of what the button opens, which also describes the field while it is closed. */
  boxId: string;
  /** The name of the button. */
  label: string;
  /** The ids of the texts that describe the button: the name of its field. */
  describedBy?: string | undefined;
  /** `value` for a button that is a word and opens the whole of what it names; else a help. */
  kind?: "value" | undefined;
  /** True for a help whose button has nothing after it on its line. */
  beside?: boolean | undefined;
}>();
defineSlots<{
  /** What the button opens. */
  default?: () => unknown;
  /** What the button shows, in place of the sign of a help. */
  trigger?: () => unknown;
}>();

const button = useTemplateRef<HTMLButtonElement>("button");
const box = useTemplateRef<HTMLElement>("box");
const { open, toggle, entered, gone, left, keyed, used } = useHintHelp(button, box, () => ({
  beside: props.beside === true,
  fills: props.kind !== "value",
}));
defineExpose({
  /** Gives the focus to the button. */
  focus: (): void => button.value?.focus(),
});
</script>

<template>
  <span
    class="hint-popover"
    :class="{ 'hint-popover--value': kind === 'value' }"
    @focusout="left"
    @keydown="keyed"
    @pointerenter="entered"
    @pointerleave="gone"
  >
    <!-- A press does not take the focus from what has it: in some engines a button takes none. -->
    <button
      ref="button"
      :class="kind === 'value' ? 'hint-popover__name' : 'hint-popover__button'"
      type="button"
      :aria-label="label"
      :aria-describedby="describedBy"
      :aria-expanded="open"
      :aria-controls="boxId"
      @mousedown.prevent
      @click="toggle"
    >
      <slot name="trigger"><AppIcon name="info" :size="16" /></slot>
    </button>
    <!-- The mark tells the foot of a page that the focus here moves nothing. A press or a selection
         here brings the focus, and what is in use stays open. -->
    <span
      :id="boxId"
      ref="box"
      class="hint-popover__box"
      tabindex="-1"
      :hidden="!open"
      data-hint-box
      @focusin="used"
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
    /* The sign stays in the middle also when it takes all of the button, over its edge. */
    place-content: center;
    place-items: center;
    width: max(var(--target-min), 1rem);
    height: max(var(--target-min), 1rem);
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

  /* The sign of a help grows with the text. */
  .hint-popover__button > .app-icon {
    width: 1rem;
    height: 1rem;
  }

  .hint-popover__button:hover {
    background: var(--color-accent-tint);
    color: var(--color-accent);
  }

  /* It holds the place of what it opens. */
  .hint-popover--value {
    display: inline-flex;
    position: relative;
  }

  /* A word with the quiet sign of one that can be looked up, and no higher than its line. */
  .hint-popover__name {
    display: inline-flex;
    align-items: center;
    min-width: var(--target-min);
    min-height: var(--target-min);
    margin-block: calc((1lh - var(--target-min)) / 2);
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-ink);
    font: inherit;
    font-weight: var(--weight-strong);
    text-align: start;
    text-decoration: underline dotted var(--color-ink-3) 1.5px;
    text-underline-offset: 0.25em;
    overflow-wrap: anywhere;
    cursor: pointer;
  }

  .hint-popover__name:hover,
  .hint-popover__name[aria-expanded="true"] {
    color: var(--color-accent);
    text-decoration: underline solid currentColor 1.5px;
  }

  /* Its place and its size are written on it when it opens, from what is measured then. */
  .hint-popover__box {
    --hint-top: 0px;
    --hint-left: 0px;
    --hint-width: max-content;
    --hint-most: 20rem;
    /* Not a share of what holds it, which can be a word: WebKit keeps the heights of the first
       layout of what is in the box. */
    --hint-column: 100vw;
    --hint-room: 100vh;
    --hint-shift: 0px;

    position: absolute;
    top: var(--hint-top);
    left: var(--hint-left);
    z-index: calc(var(--layer-list) + 2);
    width: var(--hint-width);
    max-width: min(var(--hint-most), var(--hint-column));
    max-height: var(--hint-room);
    translate: 0 var(--hint-shift);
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

  .hint-popover--value > .hint-popover__box {
    --hint-most: 27rem;
  }
}
</style>
