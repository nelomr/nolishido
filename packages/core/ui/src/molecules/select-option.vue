<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import AppIcon from "../atoms/app-icon.vue";
import type { SelectOption } from "./choice-option.ts";

defineProps<{
  uid: string;
  option: SelectOption;
  chosen: boolean;
  active: boolean;
  ringed: boolean;
}>();
// The template points on `pointermove`, which does not come when the list scrolls under a pointer
// that is still.
defineEmits<{ pick: []; point: [] }>();
</script>

<template>
  <div
    :id="uid"
    class="select-option"
    :class="{
      'select-option--active': active,
      'select-option--chosen': chosen,
      'select-option--ringed': ringed,
      'select-option--off': option.disabled,
    }"
    role="option"
    :aria-selected="chosen"
    :aria-disabled="option.disabled ? 'true' : undefined"
    @click="$emit('pick')"
    @pointermove="$emit('point')"
  >
    <span class="select-option__mark"><AppIcon v-if="chosen" name="check" :size="16" /></span>
    <span class="select-option__words">
      <bdi :lang="option.lang || undefined">{{ option.label }}</bdi>
      <span v-if="option.note" class="select-option__note">
        <template v-if="option.noteLead"><bdi>{{ option.noteLead }}</bdi>{{ " " }}</template>
        <bdi :lang="option.noteLang || undefined">{{ option.note }}</bdi>
      </span>
    </span>
  </div>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .select-option {
    --option-mark-ink: var(--color-accent);
    --option-note-ink: var(--color-ink-3);

    display: flex;
    gap: var(--space-2);
    padding: calc(var(--space-1) + var(--space-0-5)) var(--space-2);
    border-radius: var(--radius-control);
    overflow-wrap: anywhere;
    cursor: pointer;
    -webkit-user-select: none;
    user-select: none;
  }

  .select-option--active {
    background: var(--color-shell);
  }

  /* After the active one, so that the chosen one keeps its ground while it is pointed at. */
  .select-option--chosen {
    background: var(--color-accent-tint);
    font-weight: var(--weight-strong);
  }

  /* A ground alone does not show where the keys are. */
  .select-option--ringed {
    outline: var(--focus-ring-width) solid var(--color-accent);
    outline-offset: calc(var(--focus-ring-width) * -1);
  }

  .select-option--off {
    color: var(--color-ink-3);
    cursor: not-allowed;
  }

  /* Always there, so that the names are in one column. */
  .select-option__mark {
    display: flex;
    flex: none;
    align-items: center;
    width: var(--icon-16);
    height: 1lh;
    color: var(--option-mark-ink);
  }

  .select-option__words {
    flex: 1;
    min-width: 0;
  }

  .select-option__note {
    display: block;
    color: var(--option-note-ink);
    font-size: var(--text-xs);
    font-weight: var(--weight-regular);
  }

  @media (forced-colors: active) {
    /* As a native option that cannot be chosen. */
    .select-option--off {
      --option-mark-ink: GrayText;
      --option-note-ink: GrayText;

      color: GrayText;
    }

    .select-option--active {
      outline: var(--focus-ring-width) solid Highlight;
      outline-offset: calc(var(--focus-ring-width) * -1);
    }
  }
}
</style>
