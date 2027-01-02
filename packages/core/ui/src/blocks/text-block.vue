<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { computed } from "vue";

import ValueText from "../atoms/value-text.vue";
import { lineGroups } from "./line-groups.ts";
import { hasShortRows } from "./short-rows.ts";
import type { TextLine } from "./text-line.ts";
import { valueSigns } from "./value-signs.ts";

const props = defineProps<{
  /** The lines, in the order in which they are read. */
  lines: readonly TextLine[];
  /** The language of the data, when the app says it. */
  dataLang?: string | undefined;
}>();

const groups = computed(() => lineGroups(props.lines));
</script>

<template>
  <div v-if="lines.length > 0" class="text-block">
    <template v-for="(group, index) in groups" :key="index">
      <!-- With no mark of the browser, WebKit takes it for a list only when it says so. -->
      <ul
        v-if="group.kind === 'list'"
        class="text-block__group text-block__list"
        :class="{ 'text-block__list--short': hasShortRows(group.items) }"
        role="list"
      >
        <li
          v-for="(pieces, row) in group.items"
          :key="row"
          class="text-block__item"
          dir="auto"
          :lang="dataLang || undefined"
        >
          <template v-for="(piece, place) in valueSigns(pieces)" :key="place"
            ><ValueText
              v-if="piece.kind === 'value'"
              :value="piece"
              :before="piece.before"
              :after="piece.after"
            /><template v-else>{{ piece.text }}</template></template
          >
        </li>
      </ul>
      <p v-else-if="group.kind === 'note'" class="text-block__group text-block__note" dir="auto">
        {{ group.text }}
      </p>
      <p
        v-else
        class="text-block__group text-block__sentence"
        dir="auto"
        :lang="dataLang || undefined"
      >
        <template v-for="(piece, place) in valueSigns(group.pieces)" :key="place"
          ><ValueText
            v-if="piece.kind === 'value'"
            :value="piece"
            :before="piece.before"
            :after="piece.after"
          /><template v-else>{{ piece.text }}</template></template
        >
      </p>
    </template>
  </div>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .text-block {
    /* How big its sentences are. Items and notes keep their own size. */
    --text-block-sentence-size: var(--text-lg);

    overflow-wrap: anywhere;
  }

  .text-block__group {
    margin: 0;
  }

  .text-block__group + .text-block__group {
    margin-top: var(--space-3);
  }

  .text-block__sentence {
    --value-text-weight: var(--weight-strong);

    color: var(--color-ink);
    font-size: var(--text-block-sentence-size);
    line-height: var(--leading-ui);
  }

  /* Two sentences read as one text. */
  .text-block__sentence + .text-block__sentence {
    margin-top: 0;
  }

  .text-block__list {
    padding: 0;
    list-style: none;
  }

  /* Many short rows are read down one column and then the other. With no room for both there is one. */
  .text-block__list--short {
    columns: 13rem 2;
    column-gap: var(--space-3);
    max-inline-size: calc(26rem + var(--space-3));
  }

  /* Its room and its mark are of each item, so that they are at the side where its own line begins. */
  .text-block__item {
    --value-text-color: var(--color-ink);

    position: relative;
    padding-block: var(--space-1);
    padding-inline-start: var(--list-indent);
    color: var(--color-ink-2);
    font-size: var(--text-md);
    line-height: var(--leading-ui);
    text-align: start;
    break-inside: avoid;
  }

  /* A square in the middle of the first line, of which the shape of the mark is cut. */
  .text-block__item::before {
    position: absolute;
    inset-block-start: calc(var(--space-1) + (1lh - var(--list-mark-size)) / 2);
    inset-inline-start: 0;
    width: var(--list-mark-size);
    height: var(--list-mark-size);
    background: var(--color-ink-3);
    clip-path: var(--list-mark-clip);
    content: "";
  }

  /* A shape that points somewhere points to the words. */
  .text-block__item:dir(rtl)::before {
    scale: -1 1;
  }

  @media (forced-colors: active) {
    .text-block__item::before {
      background: CanvasText;
    }
  }

  .text-block__note {
    color: var(--color-ink-3);
    font-size: var(--text-sm);
  }

  .text-block__sentence + .text-block__list {
    margin-top: var(--space-2);
  }

  .text-block__list + .text-block__sentence,
  .text-block__note + .text-block__sentence {
    margin-top: var(--space-4);
  }

  /* A note ends its list: nearer to it than to what follows, and level with its words. */
  .text-block__list + .text-block__note {
    margin-top: var(--space-1);
    padding-inline-start: var(--list-indent);
  }

  .text-block__note + .text-block__list {
    margin-top: var(--space-5);
  }
}
</style>
