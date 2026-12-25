<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { ICON_SHAPES, type IconName } from "./icon-shapes.ts";

withDefaults(
  defineProps<{
    /** Which icon is drawn. */
    name: IconName;
    /** Its side in px; the line that is drawn looks as thick in all three. */
    size?: 16 | 20 | 24 | undefined;
  }>(),
  { size: 20 },
);
</script>

<template>
  <svg
    class="app-icon"
    :class="`app-icon--${size}`"
    viewBox="0 0 24 24"
    aria-hidden="true"
    focusable="false"
  >
    <template v-for="(shape, index) in ICON_SHAPES[name]" :key="index">
      <path v-if="shape.element === 'path'" :d="shape.d" />
      <circle v-else-if="shape.element === 'circle'" :cx="shape.cx" :cy="shape.cy" :r="shape.r" />
      <rect
        v-else
        :x="shape.x"
        :y="shape.y"
        :width="shape.width"
        :height="shape.height"
        :rx="shape.rx"
      />
    </template>
  </svg>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  /* The stroke is wider on a smaller icon, so that the line that is drawn stays about 1.5 px. */
  .app-icon {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .app-icon--16 {
    width: var(--icon-16);
    height: var(--icon-16);
    stroke-width: 2.25;
  }

  .app-icon--20 {
    width: var(--icon-20);
    height: var(--icon-20);
    stroke-width: 1.8;
  }

  .app-icon--24 {
    width: var(--icon-24);
    height: var(--icon-24);
    stroke-width: 1.5;
  }
}
</style>
