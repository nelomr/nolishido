<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import AboutPanel from "../components/about-panel.vue";
import { useAppInfo } from "../composables/use-app-info.ts";

const { data, error } = useAppInfo();
</script>

<template>
  <AboutPanel
    v-if="data !== undefined"
    :product-name="data.productName"
    :version="data.version"
    :identifier="data.identifier"
  />
  <p v-else-if="error !== null" role="alert">App information is unavailable.</p>
</template>
