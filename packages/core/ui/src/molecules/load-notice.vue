<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { toRef } from "vue";

import LoadNoticeView from "./load-notice-view.vue";
import type { LoadTexts } from "./load-state.ts";
import { LOADING_TEXT_DELAY_MS, useLongRunning } from "./long-running.ts";

const props = defineProps<{
  loading: boolean;
  failed: boolean;
  message: string;
  texts: LoadTexts;
}>();
defineEmits<{ retry: [] }>();

const slow = useLongRunning(
  toRef(() => props.loading),
  LOADING_TEXT_DELAY_MS,
);
</script>

<template>
  <LoadNoticeView v-bind="props" :slow="slow" @retry="$emit('retry')" />
</template>
