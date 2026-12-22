<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
defineProps<{ title: string }>();
</script>

<template>
  <h1 class="screen-header"><bdi>{{ title }}</bdi></h1>
</template>

<style scoped>
.screen-header {
  font-size: var(--text-xl);
  /* A whole number of pixels, so that the line under the title stays sharp. */
  line-height: 1.75rem;
  margin-block-end: var(--space-5);
  overflow-wrap: anywhere;
}

/* The line under the title, `--space-4` under its text. The clip leaves one hairline of a box of two,
   so that another shape has room above it and moves nothing. */
.screen-header::after {
  content: "";
  display: block;
  height: calc(var(--border-hair) * 2);
  margin-block-start: calc(var(--space-4) - var(--border-hair));
  background: var(--color-ink-3);
  clip-path: var(--screen-rule-clip);
}

/* The line is decoration. */
@media (forced-colors: active) {
  .screen-header::after {
    display: none;
  }
}
</style>
