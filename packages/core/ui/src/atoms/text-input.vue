<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { useId, useTemplateRef } from "vue";

import { describedBy, namedBy, typedText } from "./text-field.ts";

defineOptions({ inheritAttrs: false });
defineProps<{
  /** The text in the field; use it with `v-model`. */
  modelValue: string;
  /** The name of the field, seen over it. A field needs this or `labelledBy`. */
  label?: string | undefined;
  /** The language of the label, when it is data in another one. */
  labelLang?: string | undefined;
  /** The id of an element on the screen that names the field, and wins over `label`. A field needs one. */
  labelledBy?: string | undefined;
  /** What the value is counted in, seen after the field. */
  unit?: string | undefined;
  /** What to write, or an example, seen under the field. */
  hint?: string | undefined;
  /** The language of the hint, when it is data in another one. */
  hintLang?: string | undefined;
  /** Words of the app before a hint of data, such as one that says it is an example; not drawn alone. */
  hintLead?: string | undefined;
  /** Words of the app after the hint, on a line of their own; drawn also with no hint. */
  hintAfter?: string | undefined;
  /** What is wrong with the value; it marks the field and is announced. */
  error?: string | undefined;
  /** True while the field cannot be written in. */
  disabled?: boolean | undefined;
}>();
defineSlots<{
  /** What goes in the place of the words of `error`, such as with a name marked; drawn only with `error`. */
  error?: () => unknown;
}>();
defineEmits<{
  /** Told on each change that a person makes, with the whole text. */
  "update:modelValue": [value: string];
}>();

const field = useTemplateRef<HTMLInputElement>("field");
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
const unitId = `${id}-unit`;
const hintId = `${id}-hint`;
const errorId = `${id}-error`;
</script>

<template>
  <div class="text-input">
    <label v-if="label && !labelledBy" class="text-input__label" :for="id">
      <bdi :lang="labelLang || undefined">{{ label }}</bdi>
    </label>
    <!-- One element under the name, so that a grid of fields can line up names and boxes. -->
    <div class="text-input__body">
      <div class="text-input__line">
        <input
          v-bind="namedBy($attrs, labelledBy)"
          :id="id"
          ref="field"
          class="text-input__field"
          dir="auto"
          :value="modelValue"
          :disabled="disabled"
          :aria-invalid="error ? 'true' : undefined"
          :aria-describedby="
            describedBy([
              unit ? unitId : undefined,
              hint || hintAfter ? hintId : undefined,
              error ? errorId : undefined,
            ])
          "
          @input="$emit('update:modelValue', typedText($event))"
        />
        <span v-if="unit" :id="unitId" class="text-input__unit"><bdi>{{ unit }}</bdi></span>
      </div>
      <span v-if="hint || hintAfter" :id="hintId" class="text-input__hint">
        <template v-if="hint">
          <template v-if="hintLead"><bdi>{{ hintLead }}</bdi>{{ " " }}</template>
          <bdi :lang="hintLang || undefined">{{ hint }}</bdi>
        </template>
        <template v-if="hint && hintAfter">{{ " " }}</template>
        <bdi v-if="hintAfter" class="text-input__hint-after">{{ hintAfter }}</bdi>
      </span>
      <!-- Always there, so that a screen reader announces an error that arrives later. -->
      <div class="text-input__live" aria-live="polite">
        <span v-if="error" :id="errorId" class="text-input__error">
          <svg class="text-input__glyph" viewBox="0 0 12 12" aria-hidden="true" focusable="false">
            <path d="M6 0.6 11.4 6 6 11.4 0.6 6Z" />
          </svg>
          <!-- The parts of a sentence stay one text, not one column each. -->
          <span v-if="$slots.error" class="text-input__sentence">
            <slot name="error"><bdi>{{ error }}</bdi></slot>
          </span>
          <bdi v-else>{{ error }}</bdi>
        </span>
      </div>
    </div>
  </div>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .text-input,
  .text-input__body {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-1);
    overflow-wrap: anywhere;
  }

  .text-input__label {
    color: var(--color-ink-2);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
  }

  .text-input__line {
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }

  .text-input__field {
    display: block;
    flex: 1 1 0;
    min-width: 0;
    width: 100%;
    min-height: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-hair) solid var(--color-rule-strong);
    border-radius: var(--radius-control);
    background: var(--color-surface);
    color: var(--color-ink);
    font: inherit;
    font-size: var(--text-md);
    transition: border-color var(--duration-state) var(--ease-state);
  }

  .text-input__field::placeholder {
    color: var(--color-ink-3);
  }

  .text-input__field:hover {
    border-color: var(--color-ink-2);
  }

  .text-input__field:focus-visible {
    border-color: var(--color-accent);
    outline-offset: 0;
  }

  .text-input__field[aria-invalid="true"] {
    border-color: var(--color-out-of-range);
  }

  .text-input__field:disabled {
    border-color: var(--color-rule);
    background: var(--color-ground);
    color: var(--color-ink-3);
    cursor: not-allowed;
  }

  /* A short unit has its whole width; a long one breaks into lines within its part. */
  .text-input__unit {
    flex: none;
    max-width: 40%;
    overflow-wrap: anywhere;
    color: var(--color-ink);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
  }

  .text-input__hint {
    color: var(--color-ink-3);
    font-size: var(--text-xs);
  }

  .text-input__hint-after {
    display: block;
  }

  /* With nothing to say, the region takes no gap either. */
  .text-input__live:empty {
    margin-top: calc(var(--space-1) * -1);
  }

  .text-input__error {
    display: flex;
    gap: var(--space-1);
    color: var(--color-out-of-range);
    font-size: var(--text-xs);
  }

  .text-input__sentence {
    flex: 1 1 0;
    min-width: 0;
  }

  /* In the middle of the first line. */
  .text-input__glyph {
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
