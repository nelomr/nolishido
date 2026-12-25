<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
defineProps<{
  /** The state in words: a few of them, to show beside what has it. */
  label: string;
}>();
</script>

<template>
  <span class="status-badge"><bdi>{{ label }}</bdi></span>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .status-badge {
    display: inline-flex;
    align-items: center;
    width: fit-content;
    max-width: 100%;
    min-height: var(--space-5);
    padding: 0 var(--space-2);
    border: var(--border-hair) solid var(--color-rule-strong);
    border-radius: var(--radius-control);
    background: var(--color-surface);
    color: var(--color-ink-2);
    font-size: var(--text-2xs);
    font-weight: var(--weight-medium);
    overflow-wrap: anywhere;
  }
}
</style>
