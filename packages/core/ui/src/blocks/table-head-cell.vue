<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { computed } from "vue";

import AppIcon from "../atoms/app-icon.vue";
import type { TableColumn } from "./table-columns.ts";
import { orderSign, type TableOrder } from "./table-order.ts";

const props = defineProps<{
  /** The column that it names. */
  column: TableColumn;
  /** Which way the rows go by this column, if they do. */
  direction?: TableOrder["direction"] | undefined;
  /** The language of the data, when the app says it. */
  dataLang?: string | undefined;
}>();

defineEmits<{ press: [] }>();

const sign = computed(() => orderSign(props.direction));
</script>

<template>
  <th
    scope="col"
    class="table-head-cell"
    :class="`table-head-cell--${column.kind}`"
    :aria-sort="direction"
  >
    <button
      v-if="column.canOrder"
      type="button"
      class="table-head-cell__name table-head-cell__order"
      :class="{ 'table-head-cell__order--on': direction }"
      @click="$emit('press')"
    >
      <bdi :lang="dataLang || undefined">{{ column.label }}</bdi>
      <AppIcon class="table-head-cell__sign" :name="sign" :size="16" />
    </button>
    <span v-else class="table-head-cell__name">
      <bdi :lang="dataLang || undefined">{{ column.label }}</bdi>
    </span>
  </th>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .table-head-cell {
    /* No column is narrower than this: the table scrolls sideways before. */
    --table-head-cell-min: 6rem;

    padding-block: var(--space-2);
    padding-inline: 0 var(--space-4);
    border-bottom: var(--border-hair) solid var(--color-ink-3);
    color: var(--color-ink-2);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
    text-align: start;
    vertical-align: bottom;
  }

  /* Room for the focus ring, which what holds the table would cut at both ends of the head. */
  .table-head-cell:first-child {
    padding-inline-start: var(--space-1);
  }

  .table-head-cell:last-child {
    padding-inline-end: var(--space-1);
  }

  .table-head-cell--number {
    padding-inline-end: var(--space-5);
    text-align: end;
    white-space: nowrap;
  }

  /* Every name is a line of one height, with a button or not, so that the names share a line. */
  .table-head-cell__name {
    display: flex;
    align-items: center;
    min-width: var(--table-head-cell-min);
    min-height: var(--target-min);
  }

  .table-head-cell--number .table-head-cell__name {
    justify-content: flex-end;
  }

  .table-head-cell__order {
    gap: var(--space-1);
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: inherit;
    cursor: pointer;
    transition: color var(--duration-state) var(--ease-state);
  }

  .table-head-cell--number .table-head-cell__order {
    margin-inline-start: auto;
  }

  /* The name ends where its numbers end, so the sign goes before it. */
  .table-head-cell--number .table-head-cell__sign {
    order: -1;
  }

  .table-head-cell__order--on {
    color: var(--color-ink);
  }

  .table-head-cell__sign {
    color: var(--color-ink-3);
    transition: color var(--duration-state) var(--ease-state);
  }

  .table-head-cell__order--on .table-head-cell__sign {
    color: var(--color-accent);
  }
}
</style>
