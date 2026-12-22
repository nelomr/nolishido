<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import { FieldRow, ScreenHeader } from "@nolishido/ui";

import { SHELL_TEXTS } from "../../../app/shell-texts.ts";
import type { AppInfo } from "../ports/app-info-port.ts";

defineProps<{
  info: AppInfo | undefined;
  failed: boolean;
}>();
</script>

<template>
  <ScreenHeader :title="SHELL_TEXTS.about.title" />
  <dl v-if="info !== undefined">
    <FieldRow :label="SHELL_TEXTS.about.product" :value="info.productName" />
    <FieldRow :label="SHELL_TEXTS.about.version" :value="info.version" />
    <FieldRow :label="SHELL_TEXTS.about.identifier" :value="info.identifier" machine />
  </dl>
  <p v-else-if="failed" role="alert">{{ SHELL_TEXTS.about.unavailable }}</p>
</template>
