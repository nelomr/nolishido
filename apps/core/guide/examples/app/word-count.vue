<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<!-- #region app -->
<script setup lang="ts">
import { AppButton, TextArea } from "@nolishido/ui";
import { invoke } from "@tauri-apps/api/core";
import { ref } from "vue";

const text = ref("");
const words = ref<number>();
const error = ref("");

const count = async (): Promise<void> => {
  words.value = undefined;
  error.value = "";
  try {
    words.value = await invoke<number>("plugin:words|count_words", { text: text.value });
  } catch (reason) {
    error.value =
      reason === "TooLong"
        ? "Shorten the text to 10,000 characters."
        : "The words could not be counted.";
  }
};
</script>

<template>
  <form @submit.prevent="count">
    <TextArea v-model="text" label="Text" :error="error" />
    <AppButton label="Count words" type="submit" variant="primary" />
    <p role="status">{{ words === undefined ? "" : `Words: ${words}` }}</p>
  </form>
</template>
<!-- #endregion app -->
