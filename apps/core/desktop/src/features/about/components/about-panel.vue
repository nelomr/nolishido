<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { FieldRow, LoadNotice, ScreenHeader } from "@nolishido/ui";
import type { LoadState, LoadTexts } from "@nolishido/ui";

import type { AppInfo } from "../ports/app-info-port.ts";
import type { AboutTexts } from "./about-texts.ts";

defineProps<{
  state: LoadState<AppInfo>;
  loading: boolean;
  texts: AboutTexts;
  loadTexts: LoadTexts;
}>();
defineEmits<{ retry: [] }>();
</script>

<template>
  <ScreenHeader :title="texts.title" />
  <template v-if="state.status === 'success'">
    <h2 class="about-panel__product">
      <bdi>{{ state.data.productName }}</bdi>
    </h2>
    <dl>
      <FieldRow :label="texts.version" :value="state.data.version" />
    </dl>
  </template>
  <LoadNotice
    v-else
    :loading="loading"
    :failed="state.status === 'error'"
    :message="texts.unavailable"
    :texts="loadTexts"
    @retry="$emit('retry')"
  />
</template>

<style scoped>
.about-panel__product {
  margin-block-end: var(--space-3);
  font-size: var(--text-lg);
  overflow-wrap: anywhere;
}
</style>
