<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { FieldRow, ScreenHeader } from "@nolishido/ui";

import type { AppInfo } from "../ports/app-info-port.ts";
import type { AboutTexts } from "./about-texts.ts";

defineProps<{
  info: AppInfo | undefined;
  failed: boolean;
  texts: AboutTexts;
}>();
</script>

<template>
  <ScreenHeader :title="texts.title" />
  <dl v-if="info !== undefined">
    <FieldRow :label="texts.product" :value="info.productName" />
    <FieldRow :label="texts.version" :value="info.version" />
    <FieldRow :label="texts.identifier" :value="info.identifier" machine />
  </dl>
  <p v-else-if="failed" role="alert">{{ texts.unavailable }}</p>
</template>
