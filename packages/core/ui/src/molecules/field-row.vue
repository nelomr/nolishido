<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { useId } from "vue";

defineProps<{
  /** What the value is: the term of the row. */
  label: string;
  /** The language of the label, when it is data in another one. */
  labelLang?: string | undefined;
  /** The value as text; not used when the slot is given. */
  value?: string | undefined;
  /** True for a value for machines, such as an identifier, shown in the mono family. */
  machine?: boolean | undefined;
}>();
defineSlots<{
  /** What goes in the place of the value; `labelId` is the id of the term, to name or describe it. */
  default?: (props: { labelId: string }) => unknown;
}>();

const labelId = `${useId()}-label`;
</script>

<template>
  <div class="field-row">
    <dt :id="labelId" class="field-row__label">
      <bdi :lang="labelLang || undefined">{{ label }}</bdi>
    </dt>
    <dd class="field-row__value">
      <slot :label-id="labelId">
        <code v-if="machine" class="field-row__machine"><bdi>{{ value }}</bdi></code>
        <bdi v-else>{{ value }}</bdi>
      </slot>
    </dd>
  </div>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .field-row {
    display: grid;
    grid-template-columns: minmax(8rem, 13rem) minmax(0, 1fr);
    gap: var(--space-1) var(--space-3);
    container-type: inline-size;
    align-items: baseline;
    padding: var(--space-1) 0;
    overflow-wrap: anywhere;
  }

  /* A list that opens in a row goes over the rows after it. */
  .field-row:focus-within {
    position: relative;
    z-index: var(--layer-list);
  }

  .field-row__label {
    color: var(--color-ink-3);
  }

  .field-row__value {
    margin: 0;
  }

  .field-row__machine {
    font-family: var(--font-mono);
    font-size: var(--text-xs);
  }

  /* In a narrow row the value goes under the label. */
  @container (width < 28rem) {
    .field-row__label,
    .field-row__value {
      grid-column: 1 / -1;
    }

    /* With the padding of the row, --space-2 over and under each pair: more than from a name to its
       value. */
    .field-row__label {
      padding-top: calc(var(--space-2) - var(--space-1));
    }

    .field-row__value {
      padding-bottom: calc(var(--space-2) - var(--space-1));
    }
  }
}
</style>
