<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { toRef, useId, useTemplateRef } from "vue";

import AppIcon from "../atoms/app-icon.vue";
import { useGroupFolds } from "./group-folds.ts";
import { useKeptFocus } from "./kept-focus.ts";
import { isOpenNow, useSidebarNames } from "./sidebar-events.ts";
import type { FrameTexts, SidebarGroup } from "./sidebar-groups.ts";
import SidebarTooltip from "./sidebar-tooltip.vue";

const props = defineProps<{
  brandName: string;
  groups: readonly SidebarGroup[];
  current: string;
  texts: FrameTexts;
  collapsed: boolean;
  narrow: boolean;
}>();
defineEmits<{ toggle: [] }>();
defineSlots<{
  "brand-mark"?(): unknown;
  "sidebar-edge"?(): unknown;
  "current-mark"?(): unknown;
}>();

const uid = useId();
const sidebar = useTemplateRef<HTMLElement>("sidebar");
const list = useTemplateRef<HTMLElement>("list");
const button = useTemplateRef<HTMLElement>("button");
const collapsed = toRef(() => props.collapsed);
const narrow = toRef(() => props.narrow);
const folds = useGroupFolds();
const { placed, enter, leave, leaveTooltip, focus, blur, press, moved } = useSidebarNames({
  sidebar,
  list,
  button,
  collapsed,
  narrow,
  groups: toRef(() => props.groups),
});
useKeptFocus({ sidebar, collapsed, narrow });
</script>

<template>
  <nav
    ref="sidebar"
    class="app-sidebar"
    :class="{ 'app-sidebar--collapsed': collapsed }"
    :aria-label="texts.navigation"
  >
    <span v-if="$slots['sidebar-edge']" class="app-sidebar__edge" aria-hidden="true">
      <slot name="sidebar-edge" />
    </span>
    <div class="app-sidebar__top" :class="{ 'app-sidebar__top--marked': $slots['brand-mark'] }">
      <span v-if="$slots['brand-mark']" class="app-sidebar__mark" aria-hidden="true">
        <slot name="brand-mark" />
      </span>
      <span class="app-sidebar__name"><bdi>{{ brandName }}</bdi></span>
      <button
        v-if="!narrow"
        ref="button"
        type="button"
        class="app-sidebar__toggle"
        :aria-expanded="!collapsed"
        @click="(press(), $emit('toggle'))"
        @pointerenter="enter($event, { label: texts.toggleSidebar, kind: 'button' })"
        @pointerleave="leave"
        @focus="focus($event, { label: texts.toggleSidebar, kind: 'button' })"
        @blur="blur"
      >
        <AppIcon :name="collapsed ? 'panel-left-open' : 'panel-left-close'" />
        <span class="app-sidebar__toggle-name"><bdi>{{ texts.toggleSidebar }}</bdi></span>
      </button>
    </div>
    <div ref="list" class="app-sidebar__groups" @scroll="moved">
      <details
        v-for="(group, index) in groups"
        :key="group.id"
        class="app-sidebar__group"
        :open="folds.isOpen(group.id, collapsed)"
        @toggle="folds.report(group.id, isOpenNow($event), collapsed)"
      >
        <summary class="app-sidebar__title">
          <span :id="`${uid}-group-${index}`"><bdi>{{ group.label }}</bdi></span>
          <AppIcon name="chevron-down" :size="16" />
        </summary>
        <ul class="app-sidebar__items" :aria-labelledby="`${uid}-group-${index}`">
          <li v-for="item in group.items" :key="item.id">
            <a
              class="app-sidebar__item"
              :href="item.href"
              :aria-current="item.id === current ? 'page' : undefined"
              @pointerenter="enter($event, { label: item.label, kind: 'item' })"
              @pointerleave="leave"
              @focus="focus($event, { label: item.label, kind: 'item' })"
              @blur="blur"
            >
              <AppIcon :name="item.icon" />
              <span class="app-sidebar__label"><bdi>{{ item.label }}</bdi></span>
              <span
                v-if="item.id === current && $slots['current-mark']"
                class="app-sidebar__current-mark"
                aria-hidden="true"
              >
                <slot name="current-mark" />
              </span>
            </a>
          </li>
        </ul>
      </details>
    </div>
    <SidebarTooltip
      v-if="placed"
      :class="{ 'sidebar-tooltip--button': !placed.ofItem }"
      :label="placed.label"
      :top="placed.top"
      @pointerleave="leaveTooltip"
    />
  </nav>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  /* No overflow here: the tooltip leaves the box. The border shows with forced colours only. */
  .app-sidebar {
    --sidebar-pad-start: var(--space-3);
    /* With the border, the room at the right of the items is one step of 16 px. */
    --sidebar-pad-end: calc(var(--space-4) - var(--border-hair));

    position: sticky;
    top: 0;
    z-index: var(--layer-sidebar);
    display: flex;
    flex-direction: column;
    gap: var(--space-5);
    align-self: start;
    width: var(--sidebar-width);
    height: 100vh;
    padding: var(--space-3) var(--sidebar-pad-end) var(--space-4) var(--sidebar-pad-start);
    border-right: var(--border-hair) solid transparent;
    border-radius: var(--radius-panel) 0 0 var(--radius-panel);
    background: var(--color-sidebar);
    color: var(--color-sidebar-ink);
    transition: width var(--duration-state) var(--ease-state);
  }

  /* Two places for a drawing of the app, which take no pointer. The first covers the room at the right
     of the items, border included, and does not scroll. */
  .app-sidebar__edge,
  .app-sidebar__current-mark {
    position: absolute;
    inset-block: 0;
    pointer-events: none;
  }

  .app-sidebar__edge {
    right: calc(var(--border-hair) * -1);
    width: var(--space-4);
  }

  /* From the current item to the border of the sidebar. */
  .app-sidebar__current-mark {
    left: 100%;
    width: var(--sidebar-pad-end);
  }

  .app-sidebar__top {
    position: relative;
    display: grid;
    grid-template-columns: minmax(0, 1fr) 32px;
    gap: var(--space-2);
    align-items: center;
  }

  .app-sidebar__top--marked {
    grid-template-columns: 36px minmax(0, 1fr) 32px;
  }

  .app-sidebar__mark {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: var(--radius-panel);
    background: var(--color-surface);
    color: var(--color-sidebar-active-ink);
  }

  .app-sidebar__mark > :deep(*) {
    width: var(--icon-24);
    height: var(--icon-24);
  }

  .app-sidebar__name {
    overflow: hidden;
    font-size: var(--text-md);
    font-weight: var(--weight-strong);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .app-sidebar__toggle {
    position: relative;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: transparent;
    color: var(--color-sidebar-ink);
    cursor: pointer;
  }

  .app-sidebar__toggle:hover,
  .app-sidebar__title:hover {
    background: var(--color-sidebar-hover);
  }

  .app-sidebar__toggle:focus-visible,
  .app-sidebar__title:focus-visible,
  .app-sidebar__item:focus-visible {
    outline: var(--focus-ring-width) solid var(--color-sidebar-ink);
    outline-offset: 1px;
  }

  /* The groups scroll inside the sidebar. The scroller is as wide as the sidebar, so that no ring is
     cut, and a fade at each end says that the list goes on. A focused item stays clear of the fades. */
  .app-sidebar__groups {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: var(--space-5);
    min-height: 0;
    margin: calc(var(--space-3) * -1) calc(var(--sidebar-pad-end) * -1) calc(var(--space-1) * -1)
      calc(var(--sidebar-pad-start) * -1);
    padding: var(--space-3) var(--sidebar-pad-end) var(--space-5) var(--sidebar-pad-start);
    overflow: hidden auto;
    scrollbar-width: none;
    scroll-padding-block: var(--space-3) var(--space-5);
    mask-image: linear-gradient(
      to bottom,
      transparent,
      black var(--space-3),
      black calc(100% - var(--space-5)),
      transparent
    );
  }

  /* Open, a group has at once its full width, so that no label breaks into lines while the sidebar
     widens. */
  .app-sidebar:not(.app-sidebar--collapsed) .app-sidebar__group {
    min-width: calc(var(--sidebar-width) - var(--space-3) - var(--space-4));
  }

  .app-sidebar__groups::-webkit-scrollbar {
    display: none;
  }

  .app-sidebar__title {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: var(--target-min);
    padding: 0 var(--space-2);
    border-radius: var(--radius-control);
    font-size: var(--text-2xs);
    font-weight: var(--weight-strong);
    list-style: none;
    overflow-wrap: anywhere;
    cursor: pointer;
  }

  .app-sidebar__title::-webkit-details-marker {
    display: none;
  }

  .app-sidebar__title .app-icon {
    transition: transform var(--duration-state) var(--ease-state);
  }

  .app-sidebar__group:not([open]) .app-sidebar__title .app-icon {
    transform: rotate(-90deg);
  }

  .app-sidebar__items {
    display: grid;
    gap: var(--space-0-5);
    margin: var(--space-1) 0 0;
    padding: 0;
    list-style: none;
  }

  /* Positioned, so that a hidden label stays inside its item and adds no scroll to the page. */
  .app-sidebar__item {
    position: relative;
    display: grid;
    grid-template-columns: var(--icon-20) minmax(0, 1fr);
    gap: var(--space-3);
    align-items: center;
    min-height: var(--sidebar-item-height);
    padding: 0 var(--space-2) 0 var(--space-3);
    border-radius: var(--radius-panel);
    color: var(--color-sidebar-ink);
    overflow-wrap: anywhere;
    text-decoration: none;
    transition: background-color var(--duration-state) var(--ease-state);
  }

  .app-sidebar__item:hover {
    background: var(--color-sidebar-hover);
    color: var(--color-sidebar-ink);
  }

  .app-sidebar__item[aria-current="page"] {
    background: var(--color-surface);
    color: var(--color-sidebar-active-ink);
    font-weight: var(--weight-strong);
    box-shadow: var(--elevation-1);
  }

  .app-sidebar--collapsed {
    --sidebar-pad-start: var(--space-2);

    width: var(--sidebar-width-collapsed);
  }

  .app-sidebar--collapsed .app-sidebar__top {
    grid-template-columns: minmax(0, 1fr);
    justify-items: center;
  }

  .app-sidebar--collapsed .app-sidebar__toggle {
    width: 40px;
  }

  .app-sidebar--collapsed .app-sidebar__title {
    display: none;
  }

  .app-sidebar--collapsed .app-sidebar__group + .app-sidebar__group {
    padding-top: var(--space-3);
    border-top: var(--border-hair) solid var(--color-sidebar-tick);
  }

  .app-sidebar--collapsed .app-sidebar__item {
    grid-template-columns: var(--icon-20);
    justify-content: center;
    width: 40px;
    padding: 0;
  }

  /* Hidden from sight and kept for assistive technology. */
  .app-sidebar__toggle-name,
  .app-sidebar--collapsed .app-sidebar__name,
  .app-sidebar--collapsed .app-sidebar__label {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* The ring is the text of the system: the white one would not show on a light page. */
  @media (forced-colors: active) {
    /* A drawing would keep its own colours, and the border is the plain line. */
    .app-sidebar__edge,
    .app-sidebar__current-mark {
      display: none;
    }

    /* On the plain ground of the system nothing else shows that these are controls. */
    .app-sidebar__toggle,
    .app-sidebar__title,
    .app-sidebar__item {
      border: var(--border-hair) solid;
    }

    .app-sidebar__item[aria-current="page"] {
      forced-color-adjust: none;
      background: Highlight;
      color: HighlightText;
    }

    .app-sidebar__toggle:focus-visible,
    .app-sidebar__title:focus-visible,
    .app-sidebar__item:focus-visible {
      outline-color: CanvasText;
    }
  }
}
</style>
