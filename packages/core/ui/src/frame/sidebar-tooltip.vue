<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { useTemplateRef } from "vue";

import { useTooltipTop } from "./name-tooltip.ts";

// One root element, so that the listeners and classes of the sidebar reach it.
const props = defineProps<{ label: string; top: number }>();

useTooltipTop(useTemplateRef<HTMLElement>("box"), () => props.top);
</script>

<template>
  <div ref="box" class="sidebar-tooltip" data-tooltip aria-hidden="true">
    <!-- Hidden: the control already has this name. -->
    <span class="sidebar-tooltip__label"><bdi>{{ label }}</bdi></span>
  </div>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  /* The box starts where the controls end and is as high as one, so that the pointer can cross to
     the label without leaving it. */
  .sidebar-tooltip {
    --tooltip-top: 0px;

    position: absolute;
    top: var(--tooltip-top);
    left: calc(100% - var(--space-4) + var(--border-hair));
    display: flex;
    align-items: center;
    min-height: var(--sidebar-item-height);
    padding-left: calc(var(--space-4) + var(--space-0-5));
    transform: translateY(-50%);
  }

  .sidebar-tooltip--button {
    min-height: var(--control-height);
  }

  /* A short name is one line. A long one takes more, and stays inside the window. */
  .sidebar-tooltip__label {
    flex: none;
    width: max-content;
    max-width: calc(100vw - var(--sidebar-width) - var(--space-6));
    overflow-wrap: anywhere;
    padding: var(--space-1) var(--space-2);
    border: var(--border-hair) solid transparent;
    border-radius: var(--radius-control);
    background: var(--color-ink);
    color: var(--color-surface);
    font-size: var(--text-xs);
    font-weight: var(--weight-medium);
    box-shadow: var(--elevation-2);
  }
}
</style>
