<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { computed, useTemplateRef } from "vue";

import TableBodyRow from "./table-body-row.vue";
import type { TableColumn } from "./table-columns.ts";
import TableHeadCell from "./table-head-cell.vue";
import { directionOf, type TableOrder } from "./table-order.ts";
import type { DrawnRow, RowSpaces } from "./table-window.ts";
import { useColumnWidths } from "./use-column-widths.ts";
import { useWiderThanPlace } from "./use-wider-than-place.ts";

const props = defineProps<{
  /** The name of the table, which is read. */
  name: string;
  columns: readonly TableColumn[];
  /** The rows to draw, with their cells in the order of the columns. */
  rows: readonly DrawnRow[];
  /** The words that say that there is no row, when there is none. */
  empty?: string | undefined;
  /** What a long table says of how many rows it has. A table drawn whole says nothing. */
  rowCount?: number | undefined;
  /** The room of the rows of a long table that are not drawn. */
  spaces?: RowSpaces | undefined;
  /** Takes each row of a long table, to measure it. */
  measure?: ((part: unknown) => void) | undefined;
  order?: TableOrder | undefined;
  /** The language of the data, when the app says it. */
  dataLang?: string | undefined;
}>();

defineEmits<{ press: [column: string] }>();

const region = useTemplateRef<HTMLElement>("region");
const table = useTemplateRef<HTMLTableElement>("table");
const head = useTemplateRef<HTMLElement>("head");
// Only a place that can be scrolled sideways is a region of its own, and takes the focus for the keys.
const wider = useWiderThanPlace(region, table);
const long = computed(() => props.rowCount !== undefined);
const scrolls = computed(() => long.value || wider.value);
useColumnWidths({
  region,
  table,
  columns: () => JSON.stringify(props.columns.map(({ id, label, kind }) => [id, label, kind])),
  ready: () => long.value && props.rows.some((row) => row.waiting === undefined),
});

// A ref is always a function: a table drawn whole measures no row.
const measureRow = computed(() => props.measure ?? (() => {}));

// Written by the script: the policy of the apps refuses a `style` attribute.
const writeHeight = (element: HTMLElement, { value }: { value: number }): void => {
  element.style.setProperty("height", `${value}px`);
};
// Written while the rows are replaced and not after: a height that is read in between would find the
// rows gone and their room not yet there, and the browser would take the scroll back.
const vHeight = { beforeMount: writeHeight, beforeUpdate: writeHeight };

defineExpose({ region, head });
</script>

<template>
  <div
    ref="region"
    class="table-block"
    :class="{ 'table-block--long': long }"
    :role="scrolls ? 'region' : undefined"
    :aria-label="scrolls ? name : undefined"
    :tabindex="scrolls ? 0 : undefined"
  >
    <table ref="table" class="table-block__table" :aria-label="name" :aria-rowcount="rowCount">
      <colgroup v-if="long">
        <col v-for="place in columns.length" :key="place" />
      </colgroup>
      <thead ref="head" :class="{ 'table-block__head--sticky': long }">
        <tr :aria-rowindex="long ? 1 : undefined">
          <TableHeadCell
            v-for="(column, place) in columns"
            :key="place"
            :column="column"
            :direction="directionOf(order, column.id)"
            :data-lang="dataLang"
            @press="$emit('press', column.id)"
          />
        </tr>
      </thead>
      <tbody>
        <tr v-if="spaces && spaces.before > 0" aria-hidden="true">
          <td v-height="spaces.before" class="table-block__space" :colspan="columns.length"></td>
        </tr>
        <TableBodyRow
          v-for="row in rows"
          :key="row.key"
          :ref="measureRow"
          :cells="row.cells"
          :waiting="row.waiting"
          :data-lang="dataLang"
          :data-index="row.place"
          :aria-rowindex="row.place === undefined ? undefined : row.place + 2"
        />
        <tr v-if="spaces && spaces.after > 0" aria-hidden="true">
          <td v-height="spaces.after" class="table-block__space" :colspan="columns.length"></td>
        </tr>
        <tr v-if="empty !== undefined">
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
    /* How high a long table is before it scrolls inside itself. */
    --table-block-height: 32rem;

    /* The words that are read and not seen are placed inside, and scroll with their rows. */
    position: relative;
    min-width: 0;
    /* Room for the ring of the focus, which what scrolls would cut, out of the place of the table so
       that its words and lines begin where the text around it does. At its beginning alone: at its end
       it would make a page with no margins scroll sideways. */
    padding-inline-start: var(--space-1);
    margin-inline-start: calc(var(--space-1) * -1);
    overflow-x: auto;
    overflow-wrap: anywhere;
  }

  .table-block--long {
    max-height: var(--table-block-height);
    overflow-y: auto;
    /* The window of rows keeps the place of the scroll itself. */
    overflow-anchor: none;
    scrollbar-gutter: stable;
  }

  .table-block__head--sticky {
    position: sticky;
    top: 0;
    z-index: 1;
    background: var(--color-surface);
  }

  .table-block__space {
    padding: 0;
  }

  .table-block__table {
    width: 100%;
    border-collapse: separate;
    border-spacing: 0;
  }

  .table-block__empty {
    padding-block: var(--space-2);
    padding-inline: 0 var(--space-1);
    border-bottom: var(--border-hair) solid var(--color-rule);
    color: var(--color-ink-3);
  }
}
</style>
