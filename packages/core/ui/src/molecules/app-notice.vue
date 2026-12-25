<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { computed, nextTick, useId, useTemplateRef, watch } from "vue";

import { NOTICE_SIGNS, type NoticeTone, placeOf } from "./notice-tone.ts";

const props = defineProps<{
  /** How much it asks of who reads it; `error` is announced at once. */
  tone: NoticeTone;
  /** A short line that names what happened. */
  title?: string | undefined;
  /** What happened, or what to do. With no title and no text, nothing is shown. */
  text?: string | undefined;
}>();
defineSlots<{
  /** What goes in the place of the words of `text`, such as with a name marked; drawn only with `text`. */
  text?: () => unknown;
}>();

const root = useTemplateRef<HTMLElement>("root");
const boxNow = (): HTMLElement | null =>
  root.value?.querySelector<HTMLElement>(".app-notice__box") ?? null;
defineExpose({
  /** Gives the focus to what the notice says; with nothing to say it does nothing. */
  focus: (): void => boxNow()?.focus(),
});

const id = useId();
const titleId = `${id}-title`;
const textId = `${id}-text`;
const place = computed(() => placeOf(props.tone, props.title, props.text));

// In the other region the box is a new element: one that had the focus gives it to the new one. This
// runs before the old one is taken out, which leaves the focus around the notice unless the app has
// taken it elsewhere.
watch(place, () => {
  const box = boxNow();
  if (box !== null && box === document.activeElement) {
    void nextTick(() => {
      if (document.activeElement?.contains(root.value) ?? true) {
        boxNow()?.focus({ preventScroll: true });
      }
    });
  }
});
</script>

<template>
  <div ref="root" class="app-notice">
    <!-- Both are always there, so that a screen reader announces what arrives in them later. -->
    <div v-for="region in ['alert', 'status']" :key="region" :role="region">
      <div
        v-if="region === place"
        class="app-notice__box"
        :class="`app-notice__box--${tone}`"
        role="group"
        tabindex="-1"
        :aria-labelledby="title ? titleId : textId"
        :aria-describedby="title && text ? textId : undefined"
      >
        <svg class="app-notice__sign" viewBox="0 0 12 12" aria-hidden="true" focusable="false">
          <path :d="NOTICE_SIGNS[tone]" />
        </svg>
        <div class="app-notice__words">
          <p v-if="title" :id="titleId" class="app-notice__title"><bdi>{{ title }}</bdi></p>
          <p v-if="text" :id="textId" class="app-notice__text">
            <slot name="text"><bdi>{{ text }}</bdi></slot>
          </p>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .app-notice {
    /* The line of the sign and what fills it: those of the neutral tone. */
    --notice-sign-line: var(--color-accent);
    --notice-sign-fill: var(--color-surface);

    /* A line that a person can read; here, on the root, so that a class of the app changes it. */
    max-width: 40rem;
    overflow-wrap: anywhere;
  }

  .app-notice__box {
    display: flex;
    width: fit-content;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    border: var(--border-hair) solid;
    border-radius: var(--radius-control);
    color: var(--color-ink);
  }

  /* It takes the focus from the app, and it is not a control. */
  .app-notice__box:focus-visible {
    outline: none;
  }

  .app-notice__box--neutral {
    border-color: var(--color-accent);
    background: var(--color-accent-tint);
  }

  .app-notice__box--warning {
    border-color: var(--color-watch);
    background: var(--color-watch-tint);
    --notice-sign-line: var(--color-watch);
    --notice-sign-fill: var(--color-watch-lamp);
  }

  .app-notice__box--error {
    border-color: var(--color-out-of-range);
    background: var(--color-out-of-range-tint);
    --notice-sign-line: var(--color-out-of-range);
    --notice-sign-fill: var(--color-out-of-range-lamp);
  }

  /* In the middle of the first line. */
  .app-notice__sign {
    flex: none;
    width: var(--space-3);
    height: var(--space-3);
    margin-block-start: calc((1lh - var(--space-3)) / 2);
    fill: var(--notice-sign-fill);
    stroke: var(--notice-sign-line);
    stroke-width: 1.2;
  }

  .app-notice__words {
    min-width: 0;
  }

  .app-notice__title {
    margin: 0;
    font-weight: var(--weight-strong);
  }

  .app-notice__text {
    margin: 0;
  }
}
</style>
