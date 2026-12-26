<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { hasDirectionCharacters, type ShownValue } from "./shown-value.ts";

defineProps<{
  /** The value to show. */
  value: ShownValue;
}>();
</script>

<template>
  <bdi
    class="value-text"
    :class="[
      `value-text--${value.form}`,
      { 'value-text--boxed': hasDirectionCharacters(value.text) },
    ]"
    >{{ value.text }}</bdi
  >
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  /* What holds the value says how it stands out; with nothing said, it looks like what is around it. */
  .value-text {
    color: var(--value-text-color);
    font-weight: var(--value-text-weight);
  }

  /* A number breaks only when it is longer than its line: as a box, it goes to the next one first.
     What holds it can keep it in one line. */
  .value-text--number {
    display: var(--value-text-number-display, inline-block);
    max-width: 100%;
    overflow-wrap: anywhere;
    vertical-align: top;
    white-space: var(--value-text-number-space, normal);
  }

  /* A box of its own, which no character of its text can leave. */
  .value-text--boxed {
    display: inline-block;
    max-width: 100%;
    vertical-align: top;
  }

  .value-text--missing {
    color: var(--color-ink-3);
    font-weight: var(--weight-regular);
  }
}
</style>
