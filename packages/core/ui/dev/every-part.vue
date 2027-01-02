<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import {
  computed,
  type FunctionalComponent,
  h,
  nextTick,
  onMounted,
  shallowReactive,
  shallowRef,
} from "vue";

import { type Drawing, EXAMPLES } from "../tests/component-examples.ts";
import { samplesOf } from "./sample-texts.ts";

/** The frame takes the whole window, so it is seen alone; its sample item leads to `#item`. */
const FRAME = "AppFrame";
const FRAME_HASHES = new Set([`#${FRAME}`, "#item"]);
/** A foot is for the page that it closes: among the other parts it would move their help. */
const FOOT = "PageFoot";

const hash = shallowRef(window.location.hash);
window.addEventListener("hashchange", () => (hash.value = window.location.hash));
const alone = computed(() => FRAME_HASHES.has(hash.value));
const shown = computed(() =>
  EXAMPLES.filter(({ component }) => component !== FOOT && (component === FRAME) === alone.value),
);
const narrow = new URLSearchParams(window.location.search).has("narrow");

/** What each part has told, so that a field, a list and a select can be used. */
const told = shallowReactive(new Map<string, unknown>());

/** A state as it is mounted: with the value that it told last, if it takes one. */
const mounted = (id: string, { component, props, slots }: Drawing): FunctionalComponent => {
  return () => {
    const kept =
      "modelValue" in props
        ? {
            modelValue: told.get(id) ?? props["modelValue"],
            "onUpdate:modelValue": (value: unknown) => told.set(id, value),
          }
        : {};
    return h(component, { ...props, ...kept }, slots);
  };
};

const parts = computed(() =>
  shown.value.map(({ component, states }) => ({
    component,
    states: states.map((state) => {
      const id = `${component}, ${state.name}`;
      const texts = samplesOf(component, state.name);
      const drawing = state.drawing(texts);
      const { props } = drawing;
      return {
        id,
        name: state.name,
        drawn: mounted(id, drawing),
        texts,
        namedBy: typeof props["labelledBy"] === "string" ? props["labelledBy"] : undefined,
        open: props["open"] === true,
        wide: state.wide === true,
        // The tooltip of the sidebar is the one state that has a height given to it.
        tooltip: "top" in props,
      };
    }),
  })),
);

// An open list brings its option into view as it is drawn, which would move the page.
onMounted(async () => {
  await nextTick();
  requestAnimationFrame(() => {
    const target = document.getElementById(window.location.hash.slice(1));
    if (target === null) {
      window.scrollTo(0, 0);
    } else {
      target.scrollIntoView();
    }
  });
});
</script>

<template>
  <div class="every-part" :class="{ 'every-part--narrow': narrow, 'every-part--alone': alone }">
    <header class="every-part__head">
      <h1 class="every-part__title">Every part, in every state</h1>
      <p class="every-part__links">
        <a v-if="alone" href="#">All the parts</a>
        <a v-else :href="`#${FRAME}`">{{ FRAME }}, alone</a>
        <a href="?foot">{{ FOOT }}, under a long page</a>
        <a v-if="narrow" href="?">Full width</a>
        <a v-else href="?narrow">320 px wide</a>
      </p>
    </header>
    <section v-for="part in parts" :id="part.component" :key="part.component">
      <h2 class="every-part__part">{{ part.component }}</h2>
      <div class="every-part__states" :class="`every-part__states--${part.component}`">
        <div
          v-for="state in part.states"
          :key="state.id"
          class="every-part__state"
          :class="{
            'every-part__state--open': state.open,
            'every-part__state--tooltip': state.tooltip,
            'every-part__state--wide': state.wide,
          }"
        >
          <h3 class="every-part__name">{{ state.name }}</h3>
          <span v-if="state.namedBy" :id="state.namedBy">{{ state.texts("nameOfTheField") }}</span>
          <component :is="state.drawn" />
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
/* On the surface that the content of a frame is drawn on. */
.every-part {
  min-height: 100vh;
  padding: var(--space-5) var(--space-4) var(--space-8);
  background: var(--color-surface);
}

.every-part__title {
  font-size: var(--text-xl);
}

.every-part__links {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-4);
  margin-block: var(--space-2) 0;
}

.every-part__part {
  margin-block: var(--space-6) var(--space-3);
  padding-block-end: var(--space-1);
  border-bottom: var(--border-hair) solid var(--color-rule-strong);
  font-size: var(--text-lg);
}

.every-part__states {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(min(20rem, 100%), 1fr));
  gap: var(--space-5);
  align-items: start;
}

.every-part__states--AppIcon {
  grid-template-columns: repeat(auto-fill, minmax(9rem, 1fr));
}

.every-part__state {
  min-width: 0;
}

/* The list of the select that is in use goes over the ones that are drawn open below it. */
.every-part__state:focus-within {
  position: relative;
  z-index: calc(var(--layer-list) + 1);
}

/* A row is one column under 28rem, so it is given the whole line to show both. */
.every-part__states--FieldRow {
  grid-template-columns: minmax(0, 60rem);
}

.every-part__state--wide {
  grid-column: 1 / -1;
}

/* What an app gives to its rows: one step for all, and the widths of names and values. */
.every-part__state :deep(.long-rows--sized) {
  --field-row-step: 2.5rem;
  --field-row-name-width: 8.5rem;
  --field-row-value-width: 37rem;
}

/* In a row that is open, the buttons go beside the field, and under it with no room. */
.every-part__state :deep(.long-rows__open) {
  display: flex;
  flex-wrap: wrap;
  gap: var(--space-3);
  align-items: center;
}

/* The two stay together. As the box does, they take the room of one line, so that the row keeps
   its step. */
.every-part__state :deep(.long-rows__pair) {
  display: flex;
  gap: var(--space-3);
  margin-block: var(--field-row-bleed, 0);
}

.every-part__state :deep(.long-rows--narrow) {
  max-width: 300px;
}

/* A grid of fields is given the whole line to show its columns. */
.every-part__states--FieldGrid {
  grid-template-columns: minmax(0, 1fr);
}

.every-part--narrow .every-part__states {
  grid-template-columns: minmax(0, 320px);
}

.every-part__name {
  margin-block-end: var(--space-2);
  color: var(--color-ink-3);
  font-size: var(--text-xs);
  font-weight: var(--weight-regular);
}

/* The states of the frame are one window each. */
.every-part--alone .every-part__states {
  grid-template-columns: minmax(0, 1fr);
}

/* The tooltip is placed beside the sidebar that holds it: here a box as wide as a collapsed one. */
.every-part__state--tooltip {
  position: relative;
  width: var(--sidebar-width-collapsed);
  min-height: var(--space-8);
}

.every-part__state--tooltip :deep(.sidebar-tooltip) {
  top: var(--space-7);
}

/* A list that is drawn open is a picture of it: it stays under its control, with room of its own,
   also when it is drawn out of the window, where a part would put it over. */
.every-part__state--open {
  min-height: 14rem;
}

.every-part__state--open :deep([role="listbox"]) {
  top: calc(100% + var(--space-1));
  bottom: auto;
  max-height: var(--list-height);
}
</style>
