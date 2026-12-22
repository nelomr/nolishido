<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
defineProps<{ label: string; value: string; machine?: boolean }>();
</script>

<template>
  <div class="field-row">
    <dt class="field-row__label"><bdi>{{ label }}</bdi></dt>
    <dd class="field-row__value">
      <code v-if="machine" class="field-row__machine"><bdi>{{ value }}</bdi></code>
      <bdi v-else>{{ value }}</bdi>
    </dd>
  </div>
</template>

<style scoped>
.field-row {
  display: grid;
  grid-template-columns: minmax(8rem, 13rem) minmax(0, 1fr);
  gap: var(--space-3);
  align-items: baseline;
  padding: var(--space-2) 0;
  border-bottom: var(--border-hair) solid var(--color-rule);
  overflow-wrap: anywhere;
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
</style>
