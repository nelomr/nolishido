<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import AppIcon from "./app-icon.vue";
import type { ButtonVariant } from "./button-variant.ts";
import type { IconName } from "./icon-shapes.ts";

withDefaults(
  defineProps<{
    label: string;
    variant?: ButtonVariant;
    icon?: IconName;
    type?: "button" | "submit";
    disabled?: boolean;
  }>(),
  { variant: "secondary", type: "button" },
);
defineEmits<{ click: [event: MouseEvent] }>();
</script>

<template>
  <button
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
.app-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: var(--space-2);
  max-width: 100%;
  min-width: var(--target-min);
  min-height: var(--control-height);
  padding: 0 var(--space-4);
  border: var(--border-hair) solid var(--color-rule-strong);
  border-radius: var(--radius-control);
  background: var(--color-surface);
  color: var(--color-ink);
  font: inherit;
  font-weight: var(--weight-medium);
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
</style>
