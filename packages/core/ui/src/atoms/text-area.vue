<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { useId, useTemplateRef } from "vue";

import { describedBy, typedText } from "./text-field.ts";

defineOptions({ inheritAttrs: false });
defineProps<{
  /** The text in the field; use it with `v-model`. */
  modelValue: string;
  /** The name of the field, seen over it. */
  label: string;
  /** The language of the label, when it is data in another one. */
  labelLang?: string | undefined;
  /** What to write, or an example, seen under the field. */
  hint?: string | undefined;
  /** The language of the hint, when it is data in another one. */
  hintLang?: string | undefined;
  /** Words of the app before a hint of data, such as one that says it is an example; not drawn alone. */
  hintLead?: string | undefined;
  /** What is wrong with the text; it marks the field and is announced. */
  error?: string | undefined;
  /** True while the field cannot be written in. */
  disabled?: boolean | undefined;
}>();
defineEmits<{
  /** Told on each change that a person makes, with the whole text. */
  "update:modelValue": [value: string];
}>();

const field = useTemplateRef<HTMLTextAreaElement>("field");
defineExpose({
  /** Gives the focus to the field. */
  focus: (): void => field.value?.focus(),
  /** Gives the focus to the field and selects its text. */
  select: (): void => {
    field.value?.focus();
    field.value?.select();
  },
});

const id = useId();
const hintId = `${id}-hint`;
const errorId = `${id}-error`;
</script>

<template>
  <div class="text-area">
    <label class="text-area__label" :for="id"
      ><bdi :lang="labelLang || undefined">{{ label }}</bdi></label
    >
    <!-- One element under the name, so that a grid of fields can line up names and boxes. -->
    <div class="text-area__body">
      <textarea
        v-bind="$attrs"
        :id="id"
        ref="field"
        class="text-area__field"
        rows="1"
        dir="auto"
        :value="modelValue"
        :disabled="disabled"
        :aria-invalid="error ? 'true' : undefined"
        :aria-describedby="describedBy([hint ? hintId : undefined, error ? errorId : undefined])"
        @input="$emit('update:modelValue', typedText($event))"
      />
      <span v-if="hint" :id="hintId" class="text-area__hint">
        <template v-if="hintLead"><bdi>{{ hintLead }}</bdi>{{ " " }}</template>
        <bdi :lang="hintLang || undefined">{{ hint }}</bdi>
      </span>
      <!-- Always there, so that a screen reader announces an error that arrives later. -->
      <div class="text-area__live" aria-live="polite">
        <span v-if="error" :id="errorId" class="text-area__error">
          <svg class="text-area__glyph" viewBox="0 0 12 12" aria-hidden="true" focusable="false">
            <path d="M6 0.6 11.4 6 6 11.4 0.6 6Z" />
          </svg>
          <bdi>{{ error }}</bdi>
        </span>
      </div>
    </div>
  </div>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .text-area,
  .text-area__body {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-1);
    overflow-wrap: anywhere;
  }

  .text-area__label {
    color: var(--color-ink-2);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
  }

  /* It grows with its text: one line is as high as a button, and the most that shows is eight. */
  .text-area__field {
    display: block;
    width: 100%;
    min-height: var(--control-height);
    max-height: calc(var(--control-height) + 7lh);
    padding-block: calc((var(--control-height) - 1lh) / 2 - var(--border-hair));
    padding-inline: var(--space-3);
    border: var(--border-hair) solid var(--color-rule-strong);
    border-radius: var(--radius-control);
    background: var(--color-surface);
    color: var(--color-ink);
    font: inherit;
    font-size: var(--text-md);
    /* A whole number of px, so that eight lines are the same height in every engine. */
    line-height: round(var(--leading-ui) * 1em, 1px);
    field-sizing: content;
    overflow-y: auto;
    resize: none;
    transition: border-color var(--duration-state) var(--ease-state);
  }

  /* Where it does not grow by itself, a person can make it taller. */
  @supports not (field-sizing: content) {
    .text-area__field {
      resize: vertical;
    }
  }

  .text-area__field::placeholder {
    color: var(--color-ink-3);
  }

  .text-area__field:hover {
    border-color: var(--color-ink-2);
  }

  .text-area__field:focus-visible {
    border-color: var(--color-accent);
    outline-offset: 0;
  }

  .text-area__field[aria-invalid="true"] {
    border-color: var(--color-out-of-range);
  }

  .text-area__field:disabled {
    border-color: var(--color-rule);
    background: var(--color-ground);
    color: var(--color-ink-3);
    cursor: not-allowed;
  }

  .text-area__hint {
    color: var(--color-ink-3);
    font-size: var(--text-xs);
  }

  /* With nothing to say, the region takes no gap either. */
  .text-area__live:empty {
    margin-top: calc(var(--space-1) * -1);
  }

  .text-area__error {
    display: flex;
    gap: var(--space-1);
    color: var(--color-out-of-range);
    font-size: var(--text-xs);
  }

  /* In the middle of the first line. */
  .text-area__glyph {
    flex: none;
    width: var(--space-3);
    height: var(--space-3);
    margin-block-start: calc((1lh - var(--space-3)) / 2);
    fill: var(--color-out-of-range-lamp);
    stroke: var(--color-out-of-range);
    stroke-width: 1.2;
  }
}
</style>
