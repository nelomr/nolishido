<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { AppFrame } from "@nolishido/ui";
import type { SidebarGroup } from "@nolishido/ui";

import AboutContainer from "../features/about/containers/about-container.vue";
import ShellIcon from "./shell-icon.vue";
import { SHELL_TEXTS } from "./shell-texts.ts";

const groups: readonly SidebarGroup[] = [
  {
    id: "system",
    label: SHELL_TEXTS.systemGroup,
    items: [{ id: "about", label: SHELL_TEXTS.about.title, icon: "info", href: "#about" }],
  },
];
</script>

<template>
  <AppFrame
    :brand-name="SHELL_TEXTS.brandName"
    :groups="groups"
    current="about"
    :texts="SHELL_TEXTS.frame"
  >
    <template #brand-mark><ShellIcon /></template>
    <AboutContainer :texts="SHELL_TEXTS.about" :load-texts="SHELL_TEXTS.load" />
  </AppFrame>
</template>
