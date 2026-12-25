<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { useTemplateRef } from "vue";

import AppIcon from "./app-icon.vue";
import type { ButtonVariant } from "./button-variant.ts";
import type { IconName } from "./icon-shapes.ts";

withDefaults(
  defineProps<{
    /** The name of the button: what it does. */
    label: string;
    /** How much it stands out: `primary` for the main action, `quiet` for a minor one. */
    variant?: ButtonVariant | undefined;
    /** An icon before the label. */
    icon?: IconName | undefined;
    /** `submit` when the button sends its form. */
    type?: "button" | "submit" | undefined;
    /** True while it cannot be pressed. */
    disabled?: boolean | undefined;
  }>(),
  { variant: "secondary", type: "button" },
);
defineEmits<{
  /** Told when the button is pressed. */
  click: [event: MouseEvent];
}>();

const button = useTemplateRef<HTMLButtonElement>("button");
defineExpose({
  /** Gives the focus to the button. */
  focus: (): void => button.value?.focus(),
});
</script>

<template>
  <button
    ref="button"
    class="app-button"
    :class="`app-button--${variant}`"
    :type="type"
    :disabled="disabled"
    @click="$emit('click', $event)"
  >
    <AppIcon v-if="icon" :name="icon" :size="16" />
    <bdi>{{ label }}</bdi>
  </button>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .app-button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    width: fit-content;
    max-width: 100%;
    min-width: var(--target-min);
    min-height: var(--control-height);
    padding: var(--space-1) var(--space-4);
    border: var(--border-hair) solid var(--color-rule-strong);
    border-radius: var(--radius-control);
    background: var(--color-surface);
    color: var(--color-ink);
    font: inherit;
    font-weight: var(--weight-medium);
    text-align: start;
    overflow-wrap: anywhere;
    cursor: pointer;
    transition:
      background-color var(--duration-state) var(--ease-state),
      border-color var(--duration-state) var(--ease-state),
      color var(--duration-state) var(--ease-state),
      transform var(--duration-press) var(--ease-state);
  }

  .app-button:hover {
    border-color: var(--color-accent);
    background: var(--color-accent-tint);
  }

  .app-button:active {
    transform: translateY(1px);
  }

  .app-button--primary {
    border-color: var(--color-accent);
    background: var(--color-accent);
    color: var(--color-on-accent);
  }

  .app-button--primary:hover {
    border-color: var(--color-accent-strong);
    background: var(--color-accent-strong);
  }

  .app-button--quiet {
    border-color: transparent;
    background: transparent;
    color: var(--color-accent);
  }

  .app-button--quiet:hover {
    border-color: transparent;
    color: var(--color-accent-strong);
  }

  /* After the variants, so that no variant and no pointer makes it look usable. */
  .app-button:disabled {
    border-color: var(--color-rule);
    background: var(--color-ground);
    color: var(--color-ink-3);
    transform: none;
    cursor: not-allowed;
  }

  /* A quiet button has no edge of its own, and forced colours must still show one. */
  @media (forced-colors: active) {
    .app-button--quiet,
    .app-button--quiet:hover {
      border-color: currentColor;
    }
  }
}
</style>
