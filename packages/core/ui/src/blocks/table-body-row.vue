<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import ValueText from "../atoms/value-text.vue";
import type { TableCell } from "./table-columns.ts";

defineProps<{
  /** The cells, in the order of the columns. The first one names its row. */
  cells: readonly TableCell[];
  /** The language of the data, when the app says it. */
  dataLang?: string | undefined;
}>();
</script>

<template>
  <tr class="table-body-row">
    <component
      :is="index === 0 ? 'th' : 'td'"
      v-for="(cell, index) in cells"
      :key="cell.column"
      :scope="index === 0 ? 'row' : undefined"
      class="table-body-row__cell"
      :class="`table-body-row__cell--${cell.kind}`"
    >
      <ValueText v-if="cell.value" :value="cell.value" :lang="dataLang || undefined" />
    </component>
  </tr>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .table-body-row__cell {
    padding-block: var(--space-2);
    padding-inline: 0 var(--space-4);
    border-bottom: var(--border-hair) solid var(--color-rule);
    font-weight: var(--weight-regular);
    text-align: start;
    vertical-align: baseline;
  }

  .table-body-row__cell:last-child {
    padding-inline-end: 0;
  }

  .table-body-row__cell--number {
    padding-inline-end: var(--space-5);
    text-align: end;
    white-space: nowrap;
  }
}
</style>
