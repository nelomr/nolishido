<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { useId } from "vue";

import { describedBy, typedText } from "./text-field.ts";

defineOptions({ inheritAttrs: false });
defineProps<{
  modelValue: string;
  label: string;
  hint?: string;
  error?: string;
  disabled?: boolean;
}>();
defineEmits<{ "update:modelValue": [value: string] }>();

const id = useId();
const hintId = `${id}-hint`;
const errorId = `${id}-error`;
</script>

<template>
  <div class="text-input">
    <label class="text-input__label" :for="id"><bdi>{{ label }}</bdi></label>
    <input
      v-bind="$attrs"
      :id="id"
      class="text-input__field"
      dir="auto"
      :value="modelValue"
      :disabled="disabled"
      :aria-invalid="error ? 'true' : undefined"
      :aria-describedby="describedBy([hint ? hintId : undefined, error ? errorId : undefined])"
      @input="$emit('update:modelValue', typedText($event))"
    />
    <span v-if="hint" :id="hintId" class="text-input__hint"><bdi>{{ hint }}</bdi></span>
    <!-- Always there, so that a screen reader announces an error that arrives later. -->
    <div class="text-input__live" aria-live="polite">
      <span v-if="error" :id="errorId" class="text-input__error">
        <svg class="text-input__glyph" viewBox="0 0 12 12" aria-hidden="true" focusable="false">
          <path d="M6 0.6 11.4 6 6 11.4 0.6 6Z" />
        </svg>
        <bdi>{{ error }}</bdi>
      </span>
    </div>
  </div>
</template>

<style scoped>
.text-input {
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

.text-input__field {
  display: block;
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

.text-input__hint {
  color: var(--color-ink-3);
  font-size: var(--text-xs);
}

/* With nothing to say, the region takes no gap either. */
.text-input__live:empty {
  margin-top: calc(var(--space-1) * -1);
}

.text-input__error {
  display: flex;
  gap: var(--space-1);
  align-items: center;
  color: var(--color-out-of-range);
  font-size: var(--text-xs);
}

.text-input__glyph {
  flex: none;
  width: var(--space-3);
  height: var(--space-3);
  fill: var(--color-out-of-range-lamp);
  stroke: var(--color-out-of-range);
  stroke-width: 1.2;
}
</style>
