<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import StatusBadge from "../atoms/status-badge.vue";
import { describedBy } from "../atoms/text-field.ts";
import type { RadioOption } from "./choice-option.ts";

defineProps<{ uid: string; name: string; option: RadioOption; checked: boolean }>();
defineEmits<{ choose: [] }>();
</script>

<template>
  <label class="radio-option">
    <input
      class="radio-option__radio"
      type="radio"
      :name="name"
      :value="option.id"
      :checked="checked"
      :aria-labelledby="`${uid}-title`"
      :aria-describedby="
        describedBy([
          option.note ? `${uid}-note` : undefined,
          option.badge ? `${uid}-badge` : undefined,
        ])
      "
      @change="$emit('choose')"
    />
    <span class="radio-option__words">
      <span class="radio-option__heading">
        <span :id="`${uid}-title`" class="radio-option__title">
          <bdi :lang="option.lang || undefined">{{ option.label }}</bdi>
        </span>
        <span v-if="option.badge" class="radio-option__badge">
          <StatusBadge :id="`${uid}-badge`" :label="option.badge" />
        </span>
      </span>
      <span v-if="option.note" :id="`${uid}-note`" class="radio-option__note">
        <template v-if="option.noteLead"><bdi>{{ option.noteLead }}</bdi>{{ " " }}</template>
        <bdi :lang="option.noteLang || undefined">{{ option.note }}</bdi>
      </span>
    </span>
  </label>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .radio-option {
    display: flex;
    gap: var(--space-3);
    align-items: flex-start;
    min-width: 0;
    padding: var(--space-3) var(--space-4);
    border: var(--border-hair) solid var(--color-rule-strong);
    border-radius: var(--radius-control);
    background: var(--color-surface);
    overflow-wrap: anywhere;
    cursor: pointer;
    transition:
      background-color var(--duration-state) var(--ease-state),
      border-color var(--duration-state) var(--ease-state);
  }

  .radio-option:hover {
    border-color: var(--color-accent);
  }

  .radio-option:has(:checked) {
    border-color: var(--color-accent);
    background: var(--color-accent-tint);
  }

  /* The ring is around the whole box, which is what presses. */
  .radio-option:has(:focus-visible) {
    outline: var(--focus-ring-width) solid var(--color-accent);
    outline-offset: var(--focus-ring-offset);
  }

  .radio-option__radio {
    flex: none;
    width: var(--icon-20);
    height: var(--icon-20);
    margin: 0;
    /* In the middle of the first line of the title, whose font it takes to know how high it is. */
    margin-block-start: calc((1lh - var(--icon-20)) / 2);
    font: inherit;
    accent-color: var(--color-accent);
  }

  .radio-option__radio:focus-visible {
    outline: none;
  }

  .radio-option__words {
    display: grid;
    flex: 1;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--space-1);
    min-width: 0;
  }

  .radio-option__heading {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: center;
  }

  /* The badge is higher than a line of the title, and takes no more room than one. */
  .radio-option__badge {
    display: flex;
    margin-block: calc((1lh - var(--space-5)) / 2);
  }

  .radio-option__title {
    font-weight: var(--weight-strong);
  }

  .radio-option__note {
    color: var(--color-ink-3);
    font-size: var(--text-xs);
  }
}
</style>
