<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { useTemplateRef } from "vue";

import AppButton from "../atoms/app-button.vue";
import { useFocusHandover } from "./focus-handover.ts";
import type { LoadTexts } from "./load-state.ts";

defineProps<{
  loading: boolean;
  failed: boolean;
  message: string;
  texts: LoadTexts;
  slow: boolean;
}>();
defineEmits<{ retry: [] }>();

useFocusHandover(useTemplateRef<HTMLElement>("notice"));
</script>

<template>
  <div ref="notice" class="load-notice">
    <!-- Both are always there, so that a screen reader announces what arrives in them later. -->
    <div class="load-notice__says">
      <div role="alert">
        <p v-if="failed && !loading" class="load-notice__text"><bdi>{{ message }}</bdi></p>
      </div>
      <div role="status">
        <p v-if="loading && slow" class="load-notice__text"><bdi>{{ texts.loading }}</bdi></p>
      </div>
    </div>
    <!-- It stays and can be used while a new try runs, so that it keeps the keyboard focus. -->
    <AppButton v-if="failed" :label="texts.retry" @click="$emit('retry')" />
  </div>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .load-notice {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    justify-items: start;
    gap: var(--space-2);
    padding-block: var(--space-2);
    overflow-wrap: anywhere;
  }

  /* One line high at least, so that the button does not move while a text of one line changes. */
  .load-notice__says {
    min-block-size: calc(1em * var(--leading-ui));
  }

  .load-notice__text {
    margin: 0;
  }
}
</style>
