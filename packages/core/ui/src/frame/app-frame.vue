<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { useId, useTemplateRef } from "vue";

import AppSidebar from "./app-sidebar.vue";
import { useSidebarCollapse, windowWidthQuery } from "./sidebar-collapse.ts";
import type { FrameTexts, SidebarGroup } from "./sidebar-groups.ts";

defineProps<{
  /** The name of the app, atop the sidebar. */
  brandName: string;
  /** The groups of the sidebar and their items, in order. */
  groups: readonly SidebarGroup[];
  /** The id of the item of the screen that is shown. */
  current: string;
  /** The names for assistive technology and for the button of the sidebar. */
  texts: FrameTexts;
}>();
defineSlots<{
  /** The content of the screen, in the `main` of the page. */
  default(): unknown;
  /** The mark of the app, drawn at 24 px; hidden from assistive technology. */
  "brand-mark"?(): unknown;
  /** A drawing of the app along the right side of the sidebar; decoration only. */
  "sidebar-edge"?(): unknown;
  /** A drawing of the app from the current item to the border of the sidebar; decoration only. */
  "current-mark"?(): unknown;
}>();

const mainId = useId();
const main = useTemplateRef<HTMLElement>("main");
const { narrow, collapsed, toggle } = useSidebarCollapse(windowWidthQuery());
</script>

<template>
  <div class="app-frame">
    <!-- The click is prevented, so that the link never changes the address of the app. -->
    <a class="app-frame__skip" :href="`#${mainId}`" @click.prevent="main?.focus()">
      <bdi>{{ texts.skipToContent }}</bdi>
    </a>
    <AppSidebar
      :brand-name="brandName"
      :groups="groups"
      :current="current"
      :texts="texts"
      :collapsed="collapsed"
      :narrow="narrow"
      @toggle="toggle"
    >
      <template v-if="$slots['brand-mark']" #brand-mark><slot name="brand-mark" /></template>
      <template v-if="$slots['sidebar-edge']" #sidebar-edge><slot name="sidebar-edge" /></template>
      <template v-if="$slots['current-mark']" #current-mark><slot name="current-mark" /></template>
    </AppSidebar>
    <main :id="mainId" ref="main" class="app-frame__main" tabindex="-1"><slot /></main>
  </div>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .app-frame {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    min-height: 100vh;
  }

  /* Above the layer of the sidebar, which comes later in the page and would cover it. */
  .app-frame__skip {
    position: fixed;
    top: var(--space-2);
    left: var(--space-2);
    z-index: calc(var(--layer-sidebar) + 1);
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .app-frame__skip:focus {
    width: auto;
    height: auto;
    clip-path: none;
    padding: var(--space-2) var(--space-3);
    border: var(--border-hair) solid transparent;
    border-radius: var(--radius-control);
    background: var(--color-sidebar-hover);
    color: var(--color-sidebar-ink);
    font-weight: var(--weight-strong);
    outline: var(--focus-ring-width) solid var(--color-sidebar-ink);
    outline-offset: calc(var(--focus-ring-width) * -1);
  }

  /* One inline padding for the title of a screen and its content. */
  .app-frame__main {
    --main-pad: var(--space-5);

    min-width: 0;
    padding: var(--space-4) var(--main-pad) var(--main-pad);
    background: var(--color-surface);
  }

  /* It takes the focus from the skip link, and it is not a control. */
  .app-frame__main:focus-visible {
    outline: none;
  }

  @media (max-width: 700px) {
    .app-frame__main {
      --main-pad: var(--space-4);
    }
  }
}
</style>
