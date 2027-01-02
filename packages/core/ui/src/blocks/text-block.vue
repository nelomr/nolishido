<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { computed } from "vue";

import ValueText from "../atoms/value-text.vue";
import { lineGroups } from "./line-groups.ts";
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
      <ul v-if="group.kind === 'list'" class="text-block__group text-block__list">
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
    --text-block-indent: 1.25rem;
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
    list-style: disc;
  }

  /* The indent is of each item, so that its mark is on the side where its own line begins. */
  .text-block__item {
    --value-text-color: var(--color-ink);

    margin-inline-start: var(--text-block-indent);
    color: var(--color-ink-2);
    font-size: var(--text-sm);
  }

  .text-block__item + .text-block__item {
    margin-top: var(--space-1);
  }

  .text-block__item::marker {
    color: var(--color-ink-3);
  }

  .text-block__note {
    color: var(--color-ink-3);
    font-size: var(--text-sm);
  }
}
</style>
