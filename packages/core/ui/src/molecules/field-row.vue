<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { useId } from "vue";

defineProps<{
  /** What the value is: the term of the row. */
  label: string;
  /** The language of the label, when it is data in another one. */
  labelLang?: string | undefined;
  /** Words of the app after the label, such as that the field can be left empty; part of its name. */
  labelAfter?: string | undefined;
  /** The value as text; not used when the slot is given. */
  value?: string | undefined;
  /** True for a value for machines, such as an identifier, shown in the mono family. */
  machine?: boolean | undefined;
  /** The id of the field that the row is for; the term is then its label. */
  labelFor?: string | undefined;
}>();
defineSlots<{
  /** What goes in the place of the value; `labelId` is the id of the term, to name or describe it. */
  default?: (props: { labelId: string }) => unknown;
  /** A button of the app at the end of the row; `labelId` is the id of the term, to describe it. */
  action?: (props: { labelId: string }) => unknown;
}>();

const labelId = `${useId()}-label`;
</script>

<template>
  <div class="field-row" :class="{ 'field-row--acting': $slots.action }" data-hint-anchor>
    <dt :id="labelId" class="field-row__label">
      <label v-if="labelFor" :for="labelFor">
        <bdi :lang="labelLang || undefined">{{ label }}</bdi>
        <template v-if="labelAfter">
          {{ " " }}<bdi class="field-row__label-after">{{ labelAfter }}</bdi>
        </template>
      </label>
      <template v-else>
        <bdi :lang="labelLang || undefined">{{ label }}</bdi>
        <template v-if="labelAfter">
          {{ " " }}<bdi class="field-row__label-after">{{ labelAfter }}</bdi>
        </template>
      </template>
    </dt>
    <dd class="field-row__value">
      <slot :label-id="labelId">
        <code v-if="machine" class="field-row__machine"><bdi>{{ value }}</bdi></code>
        <bdi v-else>{{ value }}</bdi>
      </slot>
    </dd>
    <dd v-if="$slots.action" class="field-row__action">
      <slot name="action" :label-id="labelId" />
    </dd>
  </div>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  /* Each property made here from a token that nobody set is not valid, and then the fallback where
     it is used holds. */
  .field-row {
    /* A value with no button has the room of the buttons too. */
    --field-row-value-most: calc(
      var(--field-row-value-width) + var(--space-3) + var(--field-row-action-width)
    );
    --field-row-pad: calc((var(--field-row-step) - 1lh) / 2);
    /* What a box or a button takes over one line, over and under it, so that no row grows. */
    --field-row-bleed: calc((1lh - var(--control-height)) / 2 + 0 * var(--field-row-step));
    /* Nothing with a step, where the box takes the room of one line. */
    --field-row-name-drop: calc(0 * var(--field-row-step));

    display: grid;
    grid-template-columns:
      var(--field-row-name-width, minmax(8rem, 13rem))
      minmax(0, var(--field-row-value-most, 1fr));
    gap: var(--space-1) var(--space-3);
    container-type: inline-size;
    align-items: baseline;
    padding: var(--field-row-pad, var(--space-1)) 0;
    /* An engine can round a line of text down, and a row with a box in it would be higher. */
    min-height: var(--field-row-step, auto);
    overflow-wrap: anywhere;
  }

  /* The name gives way before the row is wider than its place. */
  .field-row--acting {
    grid-template-columns:
      minmax(0, var(--field-row-name-width, 13rem))
      minmax(0, var(--field-row-value-width, 1fr))
      minmax(var(--field-row-action-width), max-content);
  }

  /* A list that opens in a row goes over the rows after it. */
  .field-row:focus-within {
    position: relative;
    z-index: var(--layer-list);
  }

  .field-row__label {
    color: var(--color-ink-3);
  }

  .field-row__label-after {
    color: var(--color-ink-3);
    font-weight: var(--weight-regular);
  }

  .field-row__value {
    margin: 0;
  }

  .field-row__action {
    margin: var(--field-row-bleed, 0) 0;
  }

  /* The text in a box is on the line of the name already, and engines differ on the baseline of a
     box, which would make its row higher. */
  .field-row__value:has(input) {
    align-self: start;
  }

  .field-row__machine {
    font-family: var(--font-mono);
    font-size: var(--text-xs);
  }

  /* Beside a field with no step, the name comes down to the middle of the box, which is as high as a
     control or as its line with its edges, whichever is more. A field with its own label begins with
     it, and a row that holds rows has their names to be level with. */
  @container (width >= 28rem) {
    .field-row:has(> dd [data-hint-anchor] > :first-child input):not(:has(> dd .field-row))
      > .field-row__label {
      --field-row-box: max(
        var(--control-height),
        var(--text-md) * var(--leading-ui) + 2 * var(--border-hair)
      );

      padding-top: var(--field-row-name-drop, calc((var(--field-row-box) - 1lh) / 2));
    }
  }

  /* In a narrow row the value goes under the label. */
  @container (width < 28rem) {
    .field-row__label,
    .field-row__value {
      grid-column: 1 / -1;
    }

    /* With the padding of the row, --space-2 over and under each pair: more than from a name to its
       value. */
    .field-row__label {
      padding-top: calc(var(--space-2) - var(--space-1));
    }

    .field-row__value {
      /* Under its name a box takes all its height, or it would be over the name. */
      --field-row-bleed: 0px;

      padding-bottom: calc(var(--space-2) - var(--space-1));
    }

    /* The button is at the end of the line of the name, and the value is under both. */
    .field-row--acting > .field-row__label {
      grid-area: 1 / 1 / 2 / 3;
    }

    .field-row--acting > .field-row__value {
      grid-area: 2 / 1 / 3 / -1;
    }

    .field-row__action {
      grid-area: 1 / 3;
      justify-self: end;
    }
  }
}
</style>
