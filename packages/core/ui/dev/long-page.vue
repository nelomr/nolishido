<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<!-- A foot stays at the foot of the window only in a page of its own, longer than the window. -->
<script setup lang="ts">
import { AppButton, FieldRow, PageFoot, ScreenHeader } from "../src/index.ts";

const ROWS = Array.from({ length: 24 }, (_row, index) => ({
  id: `copy-${index + 1}`,
  name: index % 4 === 1 ? "Illustrated Atlas of the Northern Coasts" : "Shelf mark",
  value:
    index % 3 === 0
      ? "catalogue.9f2c4e8a1b7d3f60a5c8e2d4b6f901837a2c4e6b8d0f1a3c5e7b9d2f4a6c8e015"
      : "Old town",
}));
</script>

<template>
  <main class="long-page">
    <ScreenHeader title="Renew a loan" />
    <dl class="long-page__rows">
      <FieldRow v-for="row in ROWS" :key="row.id" :label="row.name" :value="row.value">
        <template #action="{ labelId }">
          <AppButton label="Change" variant="quiet" :aria-describedby="labelId" />
        </template>
      </FieldRow>
    </dl>
    <PageFoot more-label="More below">
      <AppButton label="Renew" variant="primary" />
    </PageFoot>
  </main>
</template>

<style scoped>
.long-page {
  min-height: 100vh;
  padding: var(--space-5) var(--space-4) 0;
  background: var(--color-surface);
}

/* What an app gives to its rows. */
.long-page__rows {
  --field-row-step: 2.5rem;
  --field-row-name-width: 8.5rem;
  --field-row-value-width: 37rem;
}
</style>
