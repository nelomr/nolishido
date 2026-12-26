<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
import ValueText from "../atoms/value-text.vue";
import FieldRow from "../molecules/field-row.vue";
import type { ShownField } from "./shown-field.ts";

defineProps<{
  /** The fields, in the order in which they are read. */
  fields: readonly ShownField[];
  /** The language of the data, when the app says it. */
  dataLang?: string | undefined;
}>();
</script>

<template>
  <dl v-if="fields.length > 0" class="fields-block">
    <FieldRow v-for="field in fields" :key="field.id" :label="field.label" :label-lang="dataLang">
      <ValueText :value="field.value" :lang="dataLang || undefined" />
    </FieldRow>
  </dl>
</template>
