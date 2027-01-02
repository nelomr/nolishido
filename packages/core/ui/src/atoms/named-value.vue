<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { computed, onBeforeUnmount, shallowRef, useId, useTemplateRef } from "vue";

import AppButton from "./app-button.vue";
import HintPopover from "./hint-popover.vue";

const props = defineProps<{
  /** What the value is known by: the words of the button that opens it. */
  name: string;
  /** The whole value, shown once it is open and put in the clipboard. */
  value: string;
  /** The whole name of the button, such as one that says what it shows. */
  label: string;
  /** The name of the button that copies the value. */
  copyLabel: string;
  /** What that button says once the value is copied. */
  copiedLabel: string;
  /** The language of the value, when it is data in another one. */
  valueLang?: string | undefined;
}>();
defineSlots<{
  /** A line of the app about the value, such as who calls it so. */
  default?: () => unknown;
}>();

const opener = useTemplateRef("opener");
defineExpose({
  /** Gives the focus to the name. */
  focus: (): void => opener.value?.focus(),
});

const boxId = useId();
/** It may break after a dot before anywhere else. */
const parts = computed(() => props.value.split(/(?<=\.)/));

/** How long the button says that the value was copied. */
const SAID_FOR = 2000;

const whole = useTemplateRef<HTMLElement>("whole");
const copied = shallowRef(false);
let timer: ReturnType<typeof setTimeout> | undefined;
onBeforeUnmount(() => clearTimeout(timer));

const copy = async (): Promise<void> => {
  try {
    // There is no clipboard in a page that is not secure, and one can refuse.
    await navigator.clipboard.writeText(props.value);
  } catch {
    if (whole.value !== null) {
      window.getSelection()?.selectAllChildren(whole.value);
    }
    return;
  }
  copied.value = true;
  clearTimeout(timer);
  timer = setTimeout(() => {
    copied.value = false;
  }, SAID_FOR);
};
</script>

<template>
  <span class="named-value">
    <HintPopover ref="opener" kind="value" :box-id="boxId" :label="label">
      <template #trigger><bdi>{{ name }}</bdi></template>
      <span class="named-value__open">
        <!-- No space between the parts: it would be a part of the value. -->
        <bdi ref="whole" class="named-value__whole" :lang="valueLang || undefined">
          <template v-for="(part, index) in parts" :key="index"
            ><wbr v-if="index > 0" />{{ part }}</template
          >
        </bdi>
        <bdi v-if="$slots.default" class="named-value__line"><slot /></bdi>
        <AppButton :label="copied ? copiedLabel : copyLabel" @click="copy" />
        <span class="named-value__said" role="status">
          <bdi v-if="copied">{{ copiedLabel }}</bdi>
        </span>
      </span>
    </HintPopover>
  </span>
</template>

<style scoped>
@layer nolishido.tokens, nolishido.base, nolishido.components;

@layer nolishido.components {
  .named-value__open {
    display: grid;
    gap: var(--space-2);
    justify-items: start;
    padding-block: var(--space-1);
  }

  .named-value__whole {
    user-select: text;
  }

  .named-value__line {
    color: var(--color-ink-2);
  }

  /* Said to a screen reader only: the button shows it. */
  .named-value__said {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
}
</style>
