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
  /** True while the data is asked for. */
  loading: boolean;
  /** True when it could not be got; a button to try again is shown. */
  failed: boolean;
  /** What is said when it failed. */
  message: string;
  /** The texts that every notice of a load shares. */
  texts: LoadTexts;
}>();
defineEmits<{
  /** Told when the button to try again is pressed. */
  retry: [];
}>();

const slow = useLongRunning(
  toRef(() => props.loading),
  LOADING_TEXT_DELAY_MS,
);
</script>

<template>
  <LoadNoticeView v-bind="props" :slow="slow" @retry="$emit('retry')" />
</template>
