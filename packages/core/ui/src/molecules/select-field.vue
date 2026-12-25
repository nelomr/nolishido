<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import type { SelectOption } from "./choice-option.ts";
import SelectFieldView from "./select-field-view.vue";
import { useSelect } from "./use-select.ts";

defineOptions({ inheritAttrs: false });
const props = defineProps<{
  /** The id of the chosen option; use it with `v-model`. */
  modelValue: string;
  /** The name of the select, seen over it or before it. */
  label: string;
  /** What can be chosen, in the order it is listed; one that cannot be now says why in its note. */
  options: readonly SelectOption[];
  /** True to show the name before the control, and over it only when there is no room. */
  labelBeside?: boolean | undefined;
}>();
const emit = defineEmits<{
  /** Told when another option that can be chosen is picked, with its id. */
  "update:modelValue": [id: string];
}>();

const select = useSelect({
  options: () => props.options,
  chosen: () => props.modelValue,
  choose: (id) => emit("update:modelValue", id),
});
const { open, active, byKeys, press, toggle, leave, pick, point } = select;
</script>

<template>
  <SelectFieldView
    v-bind="{ ...$attrs, ...props }"
    :open="open"
    :active="active"
    :by-keys="byKeys"
    @press="press"
    @toggle="toggle"
    @leave="leave"
    @pick="pick"
    @point="point"
  />
</template>
