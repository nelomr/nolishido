<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { canBeCutInside, hasDirectionCharacters, type ShownValue } from "./shown-value.ts";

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
      { 'value-text--cut': value.form === 'number' && canBeCutInside(value.text) },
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

  /* A number goes whole to the next line, and breaks only when it is longer than it. What holds it
     can keep it in one line. */
  .value-text--number {
    overflow-wrap: anywhere;
    vertical-align: top;
    white-space: var(--value-text-number-space, normal);
  }

  /* One that a line could cut inside goes down first as a box. One that no line can cut stays in the
     line, so that the mark after it does not begin the next one. */
  .value-text--cut {
    display: var(--value-text-number-display, inline-block);
    max-width: 100%;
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
