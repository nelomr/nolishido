<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import AboutPanel from "../components/about-panel.vue";
import type { AboutTexts } from "../components/about-texts.ts";
import { useAppInfo } from "../composables/use-app-info.ts";

defineProps<{ texts: AboutTexts }>();
const { data, error } = useAppInfo();
</script>

<template>
  <AboutPanel :info="data" :failed="error !== null" :texts="texts" />
</template>
