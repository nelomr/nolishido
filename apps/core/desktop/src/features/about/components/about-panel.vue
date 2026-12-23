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
  <dl v-if="state.status === 'success'">
    <FieldRow :label="texts.product" :value="state.data.productName" />
    <FieldRow :label="texts.version" :value="state.data.version" />
    <FieldRow :label="texts.identifier" :value="state.data.identifier" machine />
  </dl>
  <LoadNotice
    v-else
    :loading="loading"
    :failed="state.status === 'error'"
    :message="texts.unavailable"
    :texts="loadTexts"
    @retry="$emit('retry')"
  />
</template>
