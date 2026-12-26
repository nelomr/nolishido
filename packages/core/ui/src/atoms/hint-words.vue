<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
defineProps<{
  hint: string | undefined;
  hintLang: string | undefined;
  hintLead: string | undefined;
  hintAfter: string | undefined;
}>();
defineSlots<{
  /** What goes in the place of the words of `hint`. */
  default?: () => unknown;
}>();
</script>

<template>
  <span class="hint-words">
    <template v-if="hint">
      <template v-if="hintLead"><bdi>{{ hintLead }}</bdi>{{ " " }}</template>
      <slot><bdi :lang="hintLang || undefined">{{ hint }}</bdi></slot>
    </template>
    <template v-if="hint && hintAfter">{{ " " }}</template>
    <bdi v-if="hintAfter" class="hint-words__after">{{ hintAfter }}</bdi>
  </span>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .hint-words__after {
    display: block;
  }
}
</style>
