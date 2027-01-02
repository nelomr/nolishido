<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<!-- #region example -->
<script setup lang="ts">
import { AppButton, SelectField, TextInput } from "@nolishido/ui";
import type { SelectOption } from "@nolishido/ui";
import { ref, watch } from "vue";

const reader = ref("");
const branch = ref("central");
const reserved = ref(false);
const branches: readonly SelectOption[] = [
  { id: "central", label: "Central library" },
  { id: "harbour", label: "Harbour branch", note: "Closed for works", disabled: true },
];

// A change of the form is a new reservation.
watch([reader, branch], () => {
  reserved.value = false;
});
</script>

<template>
  <form class="reservation" @submit.prevent="reserved = true">
    <TextInput v-model="reader" label="Name" />
    <SelectField v-model="branch" label="Pick up at" :options="branches" />
    <AppButton
      :label="reserved ? 'Book reserved' : 'Reserve book'"
      type="submit"
      variant="primary"
    />
  </form>
</template>

<style scoped>
.reservation {
  display: grid;
  justify-items: start;
  gap: var(--space-4);
}
</style>
<!-- #endregion example -->
