<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { useId, useTemplateRef } from "vue";

import { describedBy as idsOf } from "../atoms/text-field.ts";

defineProps<{
  /** The title of the screen: its first heading. */
  title: string;
  /** A short line of the app about the screen, beside the title; it describes it. */
  note?: string | undefined;
  /** The ids of texts on the screen that describe the title too, after the note. */
  describedBy?: string | undefined;
}>();
defineSlots<{
  /** A control that goes with the whole screen, at the end of the line of the title. */
  aside?: () => unknown;
}>();

const heading = useTemplateRef<HTMLHeadingElement>("heading");
defineExpose({
  /** Gives the focus to the title, such as when the screen changes. */
  focus: (): void => heading.value?.focus(),
});

const noteId = `${useId()}-note`;
</script>

<template>
  <div class="screen-header">
    <div class="screen-header__row">
      <h1
        ref="heading"
        class="screen-header__title"
        tabindex="-1"
        :aria-describedby="idsOf([note ? noteId : undefined, describedBy || undefined])"
      >
        <bdi>{{ title }}</bdi>
      </h1>
      <p v-if="note" :id="noteId" class="screen-header__note"><bdi>{{ note }}</bdi></p>
      <div v-if="$slots.aside" class="screen-header__aside"><slot name="aside" /></div>
    </div>
  </div>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .screen-header {
    margin-block-end: var(--space-5);
    overflow-wrap: anywhere;
  }

  .screen-header__row {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: var(--space-2) var(--space-5);
  }

  .screen-header__title {
    min-width: 0;
    font-size: var(--text-xl);
    /* A whole number of pixels, so that the line under the title stays sharp. */
    line-height: 1.75rem;
    /* Its first line takes the height of a control, so it stays in its place whatever goes beside it. */
    padding-block: calc((var(--control-height) - 1.75rem) / 2);
  }

  /* It takes the focus from the app, and it is not a control. */
  .screen-header__title:focus-visible {
    outline: none;
  }

  .screen-header__note {
    margin: 0;
    color: var(--color-ink-3);
    font-size: var(--text-xs);
  }

  .screen-header__aside {
    min-width: 0;
  }

  /* The line under the title, `--space-4` under its text. The clip leaves one hairline of a box of two,
     so that another shape has room above it and moves nothing. */
  .screen-header::after {
    content: "";
    display: block;
    height: calc(var(--border-hair) * 2);
    margin-block-start: calc(var(--space-4) - var(--border-hair));
    background: var(--color-ink-3);
    clip-path: var(--screen-rule-clip);
  }

  /* The line is decoration. */
  @media (forced-colors: active) {
    .screen-header::after {
      display: none;
    }
  }
}
</style>
