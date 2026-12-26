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
  /** The words that say that the row has not come, when it has not. */
  waiting?: string | undefined;
  /** The language of the data, when the app says it. */
  dataLang?: string | undefined;
}>();
</script>

<template>
  <tr class="table-body-row">
    <component
      :is="index === 0 ? 'th' : 'td'"
      v-for="(cell, index) in cells"
      :key="index"
      :scope="index === 0 ? 'row' : undefined"
      class="table-body-row__cell"
      :class="`table-body-row__cell--${cell.kind}`"
    >
      <template v-if="waiting !== undefined">
        <span class="table-body-row__bar" aria-hidden="true"></span>
        <span class="table-body-row__waiting" dir="auto">{{ waiting }}</span>
      </template>
      <ValueText v-else-if="cell.value" :value="cell.value" :lang="dataLang || undefined" />
    </component>
  </tr>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .table-body-row__cell {
    --table-body-row-bar-height: 10px;
    --table-body-row-bar-number: 40px;
    /* A number stays in one line: the table scrolls sideways before. */
    --value-text-number-display: inline;
    --value-text-number-space: nowrap;

    padding-block: var(--space-2);
    padding-inline: 0 var(--space-4);
    border-bottom: var(--border-hair) solid var(--color-rule);
    font-weight: var(--weight-regular);
    text-align: start;
    vertical-align: baseline;
  }

  /* The values stay under their names, which leave room for the focus ring at both ends. */
  .table-body-row__cell:first-child {
    padding-inline-start: var(--space-1);
  }

  .table-body-row__cell:last-child {
    padding-inline-end: var(--space-1);
  }

  .table-body-row__cell--number {
    padding-inline-end: var(--space-5);
    text-align: end;
    white-space: nowrap;
  }

  /* In a line of text, so that the row that comes takes the same room: not every engine makes a line
     as high as its `line-height` says, and a box of that height would not follow it. */
  .table-body-row__bar {
    display: inline-block;
    width: 60%;
    height: var(--table-body-row-bar-height);
    vertical-align: middle;
    background: var(--color-shell);
  }

  .table-body-row__cell--number .table-body-row__bar {
    width: var(--table-body-row-bar-number);
  }

  .table-body-row__waiting {
    position: absolute;
    width: 1px;
    height: 1px;
    /* Out of flow at the end of its cell, it would otherwise stick out of the table. */
    margin: -1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
}
</style>
