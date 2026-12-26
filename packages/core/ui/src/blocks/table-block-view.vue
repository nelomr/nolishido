<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { useTemplateRef } from "vue";

import TableBodyRow from "./table-body-row.vue";
import type { TableCell, TableColumn } from "./table-columns.ts";
import TableHeadCell from "./table-head-cell.vue";
import { directionOf, type TableOrder } from "./table-order.ts";
import { useWiderThanPlace } from "./use-wider-than-place.ts";

defineProps<{
  /** The name of the table, which is read. */
  name: string;
  columns: readonly TableColumn[];
  /** The rows to draw, with their cells in the order of the columns. */
  rows: readonly { readonly id: string; readonly cells: readonly TableCell[] }[];
  /** The words that say that there is no row. */
  empty: string;
  order?: TableOrder | undefined;
  /** The language of the data, when the app says it. */
  dataLang?: string | undefined;
}>();

defineEmits<{ press: [column: string] }>();

const region = useTemplateRef<HTMLElement>("region");
const table = useTemplateRef<HTMLElement>("table");
// Only a place that can be scrolled sideways is a region of its own, and takes the focus for the keys.
const wider = useWiderThanPlace(region, table);
</script>

<template>
  <div
    ref="region"
    class="table-block"
    :role="wider ? 'region' : undefined"
    :aria-label="wider ? name : undefined"
    :tabindex="wider ? 0 : undefined"
  >
    <table ref="table" class="table-block__table" :aria-label="name">
      <thead>
        <tr>
          <TableHeadCell
            v-for="column in columns"
            :key="column.id"
            :column="column"
            :direction="directionOf(order, column.id)"
            :data-lang="dataLang"
            @press="$emit('press', column.id)"
          />
        </tr>
      </thead>
      <tbody>
        <TableBodyRow v-for="row in rows" :key="row.id" :cells="row.cells" :data-lang="dataLang" />
        <tr v-if="rows.length === 0">
          <td class="table-block__empty" :colspan="columns.length" dir="auto">{{ empty }}</td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .table-block {
    min-width: 0;
    overflow-x: auto;
    overflow-wrap: anywhere;
  }

  .table-block__table {
    width: 100%;
    border-collapse: separate;
    border-spacing: 0;
  }

  .table-block__empty {
    padding-block: var(--space-2);
    padding-inline: 0;
    border-bottom: var(--border-hair) solid var(--color-rule);
    color: var(--color-ink-3);
  }
}
</style>
