<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { nextTick, useId, useTemplateRef } from "vue";

import type { RadioGroup } from "./choice-option.ts";
import { followChoice } from "./radio-marks.ts";
import RadioOptionBox from "./radio-option.vue";

const props = defineProps<{
  /** The id of the chosen option; use it with `v-model`. */
  modelValue: string;
  /** What is being chosen: the name of the whole list. */
  legend: string;
  /** The options, under their groups; an id is used once in the whole list. */
  groups: readonly RadioGroup[];
}>();
const emit = defineEmits<{
  /** Told when another option is chosen, with its id. */
  "update:modelValue": [id: string];
}>();

const uid = useId();
const root = useTemplateRef<HTMLElement>("root");

/** Tells the app, and then marks what the app says is chosen. */
const choose = (id: string): void => {
  emit("update:modelValue", id);
  void nextTick(() => {
    const ids = props.groups.flatMap(({ options }) => options.map((option) => option.id));
    followChoice(root.value, ids, props.modelValue);
  });
};
</script>

<template>
  <fieldset ref="root" class="radio-list">
    <legend class="radio-list__legend"><bdi>{{ legend }}</bdi></legend>
    <div class="radio-list__groups">
      <!-- A group with no name is no group for a screen reader: it would say nothing. -->
      <component
        :is="group.label ? 'fieldset' : 'div'"
        v-for="(group, index) in groups"
        :key="index"
        class="radio-list__group"
      >
        <legend v-if="group.label" class="radio-list__group-name">
          <bdi :lang="group.lang || undefined">{{ group.label }}</bdi>
        </legend>
        <div class="radio-list__options">
          <RadioOptionBox
            v-for="(option, position) in group.options"
            :key="option.id"
            :uid="`${uid}-${index}-${position}`"
            :name="uid"
            :option="option"
            :checked="option.id === modelValue"
            @choose="choose(option.id)"
          />
        </div>
      </component>
    </div>
  </fieldset>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .radio-list {
    /* The column of the titles that have a second line. */
    --radio-list-title-width: 18rem;

    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
    overflow-wrap: anywhere;
  }

  .radio-list__legend {
    /* More than between the name of a group and its options. */
    margin-block-end: var(--space-3);
    padding: 0;
    color: var(--color-ink-2);
  }

  .radio-list__groups {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-4);
  }

  .radio-list__group {
    min-width: 0;
    margin: 0;
    padding: 0;
    border: 0;
  }

  .radio-list__group-name {
    margin-block-end: var(--space-2);
    padding: 0;
    font-size: var(--text-md);
    font-weight: var(--weight-strong);
  }

  .radio-list__options {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-2);
  }
}
</style>
