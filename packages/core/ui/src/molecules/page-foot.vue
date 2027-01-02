<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import AppIcon from "../atoms/app-icon.vue";
import { useMoreBelow } from "./use-more-below.ts";

// It is for a page that scrolls with the window, and for one foot in it.
defineProps<{
  /** The name of the button that says that there is more under the foot, and brings it. */
  moreLabel: string;
}>();
defineSlots<{
  /** What closes the page, such as its main button. */
  default?: () => unknown;
}>();

const { left, goOn } = useMoreBelow();
</script>

<template>
  <div class="page-foot" :class="{ 'page-foot--over': left }" data-page-foot>
    <div class="page-foot__content"><slot /></div>
    <button
      class="page-foot__more"
      :class="{ 'page-foot__more--none': !left }"
      type="button"
      @click="goOn"
    >
      <span class="page-foot__words"><bdi>{{ moreLabel }}</bdi></span>
      <AppIcon name="chevron-down" :size="16" />
    </button>
  </div>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .page-foot {
    display: flex;
    gap: var(--space-3);
    align-items: flex-end;
    padding-block: var(--space-3);
    border-block-start: var(--border-hair) solid var(--color-rule);
    background: var(--color-surface);
  }

  .page-foot__content {
    flex: 1 1 0;
    min-width: 0;
  }

  /* Its room stays when it goes, so nothing moves. */
  .page-foot__more {
    display: inline-flex;
    flex: none;
    gap: var(--space-1);
    align-items: center;
    justify-content: center;
    min-width: var(--target-min);
    min-height: var(--control-height);
    padding: 0 var(--space-1);
    border: var(--border-hair) solid transparent;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-ink-2);
    font: inherit;
    font-size: var(--text-xs);
    white-space: nowrap;
    cursor: pointer;
    transition:
      background-color var(--duration-state) var(--ease-state),
      color var(--duration-state) var(--ease-state);
  }

  .page-foot__more:hover {
    background: var(--color-accent-tint);
    color: var(--color-accent);
  }

  .page-foot__more--none {
    visibility: hidden;
  }

  /* In a narrow window only the arrow is seen, and the words still name the button. */
  @media (width < 34rem) {
    .page-foot__words {
      position: absolute;
      width: 1px;
      height: 1px;
      overflow: hidden;
      clip-path: inset(50%);
    }
  }

  /* In a very low window it would leave no room for the page, so it does not stay. */
  @media (height >= 30rem) {
    .page-foot {
      position: sticky;
      inset-block-end: 0;
      z-index: calc(var(--layer-list) + 1);
    }

    /* What goes on under it fades out, and is not cut through its letters. */
    .page-foot--over::before {
      content: "";
      position: absolute;
      inset-inline: 0;
      inset-block-end: calc(100% + var(--border-hair));
      height: var(--space-4);
      background: linear-gradient(transparent, var(--color-surface));
      pointer-events: none;
    }

    /* What gets the focus is brought over the foot, not under it. */
    :global(html:has(.page-foot)) {
      scroll-padding-block-end: 7rem;
    }
  }
}
</style>
