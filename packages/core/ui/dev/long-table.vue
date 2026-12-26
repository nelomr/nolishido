<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { nextTick, shallowRef } from "vue";

import TableBlock from "../src/blocks/table-block.vue";
import type { TableColumn, TableRange, TableRow } from "../src/blocks/table-columns.ts";

const props = defineProps<{
  /** How many rows there are in all. */
  total: number;
}>();

/** Up to this many rows, all are given. Over it, this many at a time, as they are asked for. */
const MOST_GIVEN = 1000;
const GIVEN_OF_MORE = 200;

const columns: readonly TableColumn[] = [
  { id: "title", label: "Title", kind: "text" },
  { id: "loan", label: "Loan", kind: "number", canOrder: true },
  { id: "branch", label: "Branch", kind: "text" },
  { id: "shelf", label: "Shelf", kind: "text" },
  { id: "lent", label: "Lent", kind: "text" },
  { id: "due", label: "Due", kind: "text" },
  { id: "renewals", label: "Renewals", kind: "number" },
  { id: "pages", label: "Pages", kind: "number" },
];

const loan = (place: number): TableRow => ({
  id: `loan-${place + 1}`,
  cells: {
    title: { text: `Atlas, volume ${place + 1}`, form: "text" },
    loan: { text: String(place + 1), form: "number" },
    branch: { text: "Old town", form: "text" },
    shelf: { text: `Maps ${(place % 40) + 1}`, form: "text" },
    lent: { text: "3 March", form: "text" },
    due: { text: "24 March", form: "text" },
    renewals: { text: String(place % 4), form: "number" },
    pages: { text: String(120 + (place % 300)), form: "number" },
  },
});

const loans = (first: number, count: number): readonly TableRow[] =>
  Array.from({ length: Math.min(count, props.total - first) }, (_row, place) =>
    loan(first + place),
  );

const first = shallowRef(0);
const rows = shallowRef(loans(0, props.total > MOST_GIVEN ? GIVEN_OF_MORE : props.total));

// Keeps what was next to the range that is asked for, so that the rows in sight do not go.
const answer = (range: TableRange): void => {
  performance.mark("rows-asked");
  const count = Math.max(GIVEN_OF_MORE, range.count);
  first.value =
    range.first > first.value ? Math.max(0, range.first + range.count - count) : range.first;
  rows.value = loans(first.value, count);
  void nextTick(() => {
    // The height is read so that the page is laid out before the measure ends.
    void document.body.offsetHeight;
    performance.measure("rows-came", "rows-asked");
  });
};
</script>

<template>
  <TableBlock
    name="Books on loan"
    :columns="columns"
    :rows="rows"
    :first="first"
    :total="{ kind: 'known', count: total }"
    :texts="{ empty: 'No loans yet', waiting: 'Not here yet' }"
    @ask-range="answer"
  />
</template>
