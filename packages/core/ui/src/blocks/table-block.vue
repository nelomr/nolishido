<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { tableFeatures, useTable } from "@tanstack/vue-table";
import { computed, useTemplateRef } from "vue";

import TableBlockView from "./table-block-view.vue";
import {
  cellsOf,
  type TableColumn,
  type TableRange,
  type TableRow,
  type TableTexts,
  type TableTotal,
} from "./table-columns.ts";
import { nextOrder, type TableOrder } from "./table-order.ts";
import { type DrawnRow, isDrawnWhole, rowsAt, rowsCovered, rowsSaid } from "./table-window.ts";
import { useRowRequests, useTableWindow } from "./use-table-window.ts";

const props = defineProps<{
  /** The name of the table, which is read. */
  name: string;
  /** The columns, in the order in which they are read. The first one names its row. */
  columns: readonly TableColumn[];
  /** The rows that are here, in the order in which they are read. */
  rows: readonly TableRow[];
  /** The words of the app. */
  texts: TableTexts;
  /** The place of the first row that is here among all, counted from 0. */
  first?: number | undefined;
  /** How many rows there are. With nothing said, those up to the last one that is here. */
  total?: TableTotal | undefined;
  /** The order that the rows have. */
  order?: TableOrder | undefined;
  /** The language of the data, when the app says it. */
  dataLang?: string | undefined;
}>();

const emit = defineEmits<{
  askOrder: [order: TableOrder];
  askRange: [range: TableRange];
}>();

// The library has the model of columns and rows, and no feature: whoever has the data orders it.
const table = useTable({
  features: tableFeatures({}),
  columns: computed(() => props.columns.map(({ id }) => ({ id }))),
  data: computed(() => props.rows),
  getRowId: (row: TableRow) => row.id,
});

// The cells are made only for the rows that are drawn.
const modelRows = computed(() => table.getRowModel().rows);

const here = computed(() => ({ first: props.first ?? 0, count: modelRows.value.length }));
const allRows = computed<TableTotal>(
  () => props.total ?? { kind: "known", count: here.value.first + here.value.count },
);
// Once long, it stays long: drawn whole again, it would move under who reads it.
const long = computed<boolean>(
  (before) => before === true || !isDrawnWhole(here.value, allRows.value),
);
const count = computed(() =>
  long.value ? rowsCovered(here.value, allRows.value) : modelRows.value.length,
);

const view = useTemplateRef("view");
const region = (): HTMLElement | null => view.value?.region ?? null;
const sight = useTableWindow({
  region,
  head: () => view.value?.head ?? null,
  long: () => long.value,
  count: () => count.value,
});
useRowRequests({
  window: sight,
  region,
  order: () => props.order,
  rows: () => (long.value ? { here: here.value, total: allRows.value } : undefined),
  ask: (range) => emit("askRange", range),
});

const drawn = computed<readonly DrawnRow[]>(() =>
  long.value
    ? rowsAt(
        sight.places.value,
        { first: here.value.first, rows: modelRows.value },
        props.columns,
        props.texts.waiting,
      )
    : modelRows.value.map((row, place) => ({
        key: place,
        cells: cellsOf(row.original, props.columns),
      })),
);
</script>

<template>
  <TableBlockView
    ref="view"
    :name="name"
    :columns="columns"
    :rows="drawn"
    :empty="count === 0 ? texts.empty : undefined"
    :row-count="long ? rowsSaid(allRows, count) : undefined"
    :spaces="long ? sight.spaces.value : undefined"
    :measure="long ? sight.measure : undefined"
    :order="order"
    :data-lang="dataLang"
    @press="(column: string) => emit('askOrder', nextOrder(order, column))"
  />
</template>
