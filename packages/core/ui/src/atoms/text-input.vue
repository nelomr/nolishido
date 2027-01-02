<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { computed, useAttrs, useId, useTemplateRef } from "vue";

import HintPopover from "./hint-popover.vue";
import HintWords from "./hint-words.vue";
import { describedBy, namedBy, typedText } from "./text-field.ts";

defineOptions({ inheritAttrs: false });
const props = defineProps<{
  /** The text in the field; use it with `v-model`. */
  modelValue: string;
  /** The name of the field, seen over it. A field needs this, `labelledBy` or the `labelFor` of its
   * row. */
  label?: string | undefined;
  /** The language of the label, when it is data in another one. */
  labelLang?: string | undefined;
  /** Words of the app after the label, such as that the field can be left empty; part of its name. */
  labelAfter?: string | undefined;
  /** The id of an element on the screen that names the field, and wins over `label`. It also describes
   * the button of the help, so a field with a help in a row needs it also with `labelFor`. */
  labelledBy?: string | undefined;
  /** What the value is counted in, seen after the field. */
  unit?: string | undefined;
  /** `short` for a value that takes little room, such as an amount or a number. */
  size?: "short" | undefined;
  /** What to write, or an example, seen under the field. */
  hint?: string | undefined;
  /** The language of the hint, when it is data in another one. */
  hintLang?: string | undefined;
  /** Words of the app before a hint of data, such as one that says it is an example; not drawn alone. */
  hintLead?: string | undefined;
  /** Words of the app after the hint, on a line of their own; drawn also with no hint. */
  hintAfter?: string | undefined;
  /** The name of the button that shows the hint, in place of the hint under the field. */
  hintLabel?: string | undefined;
  /** What is wrong with the value; it marks the field and is announced. */
  error?: string | undefined;
  /** True while the field cannot be written in. */
  disabled?: boolean | undefined;
}>();
defineSlots<{
  /** What goes in the place of the words of `hint`, such as with a name marked; drawn only with `hint`. */
  hint?: () => unknown;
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
const attrs = useAttrs();
/** The id that the app gives to the box, so that a label of the app can name it. */
const fieldId = computed(() => (typeof attrs["id"] === "string" ? attrs["id"] : id));
const unitId = `${id}-unit`;
const hintId = `${id}-hint`;
const errorId = `${id}-error`;
const labelId = `${id}-label`;
const hasHint = computed(() => Boolean(props.hint || props.hintAfter));
const helpLabel = computed(() => (hasHint.value ? props.hintLabel || undefined : undefined));
const namedAbove = computed(() => Boolean(props.label && !props.labelledBy));
</script>

<template>
  <div class="text-input" data-hint-anchor>
    <!-- The name and its button are one element, so that a grid lines it up with others. -->
    <div
      v-if="namedAbove"
      class="text-input__name"
      :class="{ 'text-input__name--helped': helpLabel }"
    >
      <label
        :id="labelId"
        class="text-input__label"
        :class="{ 'text-input__label--helped': helpLabel }"
        :for="fieldId"
      >
        <bdi :lang="labelLang || undefined">{{ label }}</bdi>
        <template v-if="labelAfter">
          {{ " " }}<bdi class="text-input__label-after">{{ labelAfter }}</bdi>
        </template>
      </label>
      <span v-if="helpLabel" class="text-input__help">
        <HintPopover :box-id="hintId" :label="helpLabel" :described-by="labelId">
          <HintWords v-bind="{ hint, hintLang, hintLead, hintAfter }">
            <template v-if="$slots.hint" #default><slot name="hint" /></template>
          </HintWords>
        </HintPopover>
      </span>
    </div>
    <!-- One element under the name, so that a grid of fields can line up names and boxes. -->
    <div class="text-input__body">
      <div
        class="text-input__line"
        :class="{
          'text-input__line--helped': helpLabel && !namedAbove,
          'text-input__line--followed': error || (hasHint && !helpLabel),
        }"
      >
        <input
          v-bind="namedBy($attrs, labelledBy)"
          :id="fieldId"
          ref="field"
          class="text-input__field"
          :class="{ 'text-input__field--short': size === 'short' }"
          dir="auto"
          :value="modelValue"
          :disabled="disabled"
          :aria-invalid="error ? 'true' : undefined"
          :aria-describedby="
            describedBy([
              unit ? unitId : undefined,
              hasHint ? hintId : undefined,
              error ? errorId : undefined,
            ])
          "
          @input="$emit('update:modelValue', typedText($event))"
        />
        <span v-if="unit" :id="unitId" class="text-input__unit"><bdi>{{ unit }}</bdi></span>
        <HintPopover
          v-if="helpLabel && !namedAbove"
          :box-id="hintId"
          :label="helpLabel"
          :described-by="labelledBy"
          beside
        >
          <HintWords v-bind="{ hint, hintLang, hintLead, hintAfter }">
            <template v-if="$slots.hint" #default><slot name="hint" /></template>
          </HintWords>
        </HintPopover>
      </div>
      <span v-if="hasHint && !helpLabel" :id="hintId" class="text-input__hint">
        <HintWords v-bind="{ hint, hintLang, hintLead, hintAfter }">
          <template v-if="$slots.hint" #default><slot name="hint" /></template>
        </HintWords>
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

  /* In a grid, the row of an empty region keeps the gap; in a column it takes it back. */
  .text-input__body {
    display: flex;
    flex-direction: column;
  }

  .text-input__label {
    display: block;
    color: var(--color-ink-2);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
  }

  /* The name and its button are one line of text. What the button takes is kept at the end of the
     row, and it holds the place of the help that opens from it. */
  .text-input__name--helped {
    /* As large as the button of the help, which grows with the text. */
    --text-input-help-size: max(var(--target-min), 1rem);
    --text-input-help-room: calc(var(--text-input-help-size) + var(--space-1));

    position: relative;
    padding-inline-end: var(--text-input-help-room);
    font-size: var(--text-xs);
  }

  .text-input__label--helped {
    display: inline;
  }

  /* After the last word of the name, with no width of its own, so that it never begins a line. The
     button is higher than a line, and takes no more room than one, so that names with and without a
     button are in line. */
  .text-input__help {
    display: inline-block;
    padding-inline-start: var(--space-1);
    margin-block: calc((1lh - var(--text-input-help-size)) / 2);
    margin-inline-end: calc(var(--text-input-help-room) * -1);
    vertical-align: top;
  }

  .text-input__label-after {
    color: var(--color-ink-3);
    font-weight: var(--weight-regular);
  }

  /* In a row with a step, the box takes the room of one line and is centred in it. */
  .text-input__line {
    margin-block: var(--field-row-bleed, 0);
    display: flex;
    gap: var(--space-2);
    align-items: center;
  }

  .text-input__line--helped {
    position: relative;
  }

  /* What is under the box has its whole gap from it. */
  .text-input__line--followed {
    margin-block-end: 0;
  }

  .text-input__field {
    display: block;
    flex: 0 1 28rem;
    min-width: 0;
    min-height: var(--control-height);
    padding: 0 var(--space-3);
    border: var(--border-hair) solid var(--color-rule-strong);
    border-radius: var(--radius-control);
    background: var(--color-surface);
    color: var(--color-ink);
    font: inherit;
    font-size: var(--text-md);
    /* A value that does not fit says that it goes on. */
    text-overflow: ellipsis;
    transition: border-color var(--duration-state) var(--ease-state);
  }

  .text-input__field--short {
    flex-basis: 10rem;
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

  /* A short unit has its whole width; a long one breaks into lines within its part, which is never
     so narrow that it breaks a common word. */
  .text-input__unit {
    flex: none;
    max-width: max(40%, 5.5em);
    overflow-wrap: anywhere;
    color: var(--color-ink);
    font-size: var(--text-sm);
    font-weight: var(--weight-medium);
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
