<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { computed, createTextVNode, Fragment, h, type VNode } from "vue";

import {
  canBeCutInside,
  codeParts,
  hasDirectionCharacters,
  isCode,
  type ShownValue,
} from "./shown-value.ts";

const props = defineProps<{
  /** The value to show. */
  value: ShownValue;
  /** The signs that open and touch the value, kept in its line. */
  before?: string | undefined;
  /** The signs that close or end and touch the value, kept in its line. */
  after?: string | undefined;
}>();

const hasSigns = computed(() => Boolean(props.before) || Boolean(props.after));

/**
 * The text of the value, with where a code can break. Any other is the one text of what holds it: a
 * text in a `v-else` has an empty one at each side, as a fragment has.
 */
const written = (text: string): VNode => {
  const [first = "", ...rest] = codeParts(text);
  const start = createTextVNode(first);
  return rest.length === 0
    ? start
    : h(Fragment, [start, ...rest.flatMap((part) => [h("wbr"), createTextVNode(part)])]);
};
</script>

<template>
  <bdi
    class="value-text"
    :class="[
      `value-text--${value.form}`,
      { 'value-text--cut': value.form === 'number' && canBeCutInside(value.text) },
      { 'value-text--code': isCode(value.text) },
      { 'value-text--boxed': hasDirectionCharacters(value.text) },
      { 'value-text--signed': hasSigns },
    ]"
    ><template v-if="hasSigns"
      >{{ before
      }}<span
        class="value-text__value"
        :class="[
          { 'value-text__value--missing': value.form === 'missing' },
          { 'value-text__value--boxed': hasDirectionCharacters(value.text) },
        ]"
        dir="auto"
        ><component :is="written(value.text)" /></span
      >{{ after }}</template
    ><component :is="written(value.text)" v-else
  /></bdi>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  /* What holds the value says how it stands out; with nothing said, it looks like what is around it. */
  .value-text,
  .value-text__value {
    color: var(--value-text-color);
    font-weight: var(--value-text-weight);
  }

  /* A number goes whole to the next line, and breaks only when it is longer than it. What holds it
     can keep it in one line. */
  .value-text--number {
    overflow-wrap: anywhere;
    vertical-align: top;
    white-space: var(--value-text-number-space, normal);
  }

  /* One that a line could cut inside goes down first as a box. One that no line can cut stays in the
     line, so that the mark after it does not begin the next one. */
  .value-text--cut {
    display: inline-block;
    /* One kept in one line can be wider than its place, and sticks out of it at the end of the line. */
    min-width: min-content;
    max-width: 100%;
  }

  /* A box of its own: a code, which goes down whole first, and a value with characters of direction,
     which none of them can leave. */
  .value-text--code,
  .value-text--boxed,
  .value-text__value--boxed {
    display: inline-block;
    max-width: 100%;
    vertical-align: top;
  }

  /* Its lines begin where those around it do, also in a line from right to left. */
  .value-text--code {
    text-align: -webkit-match-parent;
    text-align: match-parent;
  }

  .value-text--missing,
  .value-text__value--missing {
    color: var(--color-ink-3);
    font-weight: var(--weight-regular);
  }

  /* Only the value inside stands out and is isolated: its signs are of the line around them, in
     their look and in their order. */
  .value-text--signed {
    color: inherit;
    font-weight: inherit;
    direction: inherit;
    unicode-bidi: normal;
  }
}
</style>
