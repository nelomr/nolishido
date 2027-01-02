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
      <span class="radio-option__heading" :class="{ 'radio-option__heading--before': option.note }">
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
  /* No box of its own: the radio is in line with the text around the list, and the ground of the row
     goes a little out at each side. The edge is what forced colours show. */
  .radio-option {
    display: flex;
    gap: var(--space-3);
    align-items: flex-start;
    min-width: 0;
    margin-inline: calc((var(--space-3) + var(--border-hair)) * -1);
    padding: var(--space-2) var(--space-3);
    border: var(--border-hair) solid transparent;
    border-radius: var(--radius-control);
    overflow-wrap: anywhere;
    cursor: pointer;
    transition: background-color var(--duration-state) var(--ease-state);
  }

  .radio-option:hover {
    background: var(--color-ground);
  }

  .radio-option:has(:checked) {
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

  /* The second line is beside the title, and under it when it has less than its least room. */
  .radio-option__words {
    display: flex;
    flex: 1;
    flex-wrap: wrap;
    gap: var(--space-1) var(--space-4);
    align-items: baseline;
    min-width: 0;
  }

  .radio-option__heading {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    align-items: center;
    min-width: 0;
  }

  /* One column for the titles that have a second line, so that those lines begin at one place. It
     takes the whole row when its second line is under it. */
  .radio-option__heading--before {
    flex: 1 0 auto;
    width: var(--radio-list-title-width);
    max-width: 100%;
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
    /* The least room of the second line beside its title. */
    --radio-option-note-min: 14rem;

    /* It grows so much more than the title that, beside it, the column keeps its width. */
    flex: 9999 1 var(--radio-option-note-min);
    min-width: 0;
    color: var(--color-ink-3);
    font-size: var(--text-xs);
  }

  /* A list as wide as its content asks for that room too: not every engine counts the basis. */
  .radio-option__note::after {
    display: block;
    width: var(--radio-option-note-min);
    max-width: 100%;
    height: 0;
    content: "";
  }
}
</style>
