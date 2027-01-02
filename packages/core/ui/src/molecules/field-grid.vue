<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
/** @deprecated It is to go. Use `FieldRow`, which gives each value a line of its own. */
defineSlots<{
  /** The fields, as direct children. */
  default?: () => unknown;
}>();
</script>

<template>
  <div class="field-grid"><slot /></div>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .field-grid {
    /* The least width of a column and the most of a field. An app sets them again with a class. */
    --field-grid-min: 15rem;
    --field-grid-max: 20rem;

    display: grid;
    /* As many columns as there is room for at their least width. */
    grid-template-columns: repeat(auto-fill, minmax(min(var(--field-grid-min), 100%), 1fr));
    gap: var(--space-4) var(--space-5);
    align-items: start;
  }

  /* With the element, so that it weighs more than the own `display` and width of a field. */
  div.field-grid > :slotted(*) {
    max-width: var(--field-grid-max);
  }

  /* With no subgrid, each field is laid out by itself. */
  @supports (grid-template-rows: subgrid) {
    /* A field takes two rows of the grid: that of its name, and that of its box and what is under it. */
    div.field-grid > :slotted(*) {
      display: grid;
      grid-row: span 2;
      grid-template-columns: minmax(0, 1fr);
      grid-template-rows: subgrid;
      row-gap: var(--space-1);
    }

    /* A short name stays next to its box. */
    .field-grid :deep(> * > :first-child) {
      align-self: end;
    }

    /* The box and what is under it stay at their own height: stretched to a longer neighbour, the box
       would move down and the list of a select would open away from it. */
    .field-grid :deep(> * > :last-child) {
      align-self: start;
    }
  }
}
</style>
