<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<!-- #region app -->
<script setup lang="ts">
import { AppFrame, FieldsBlock, LoadNotice, ScreenHeader } from "@nolishido/ui";
import type { FrameTexts, LoadState, LoadTexts, ShownField, SidebarGroup } from "@nolishido/ui";
import { invoke } from "@tauri-apps/api/core";
import { computed, onMounted, shallowRef } from "vue";

// What the `app_info` command of the shell answers.
interface AppInfo {
  readonly version: string;
  readonly identifier: string;
  readonly productName: string;
}

const groups: readonly SidebarGroup[] = [
  {
    id: "app",
    label: "App",
    items: [{ id: "about", label: "About", icon: "info", href: "#about" }],
  },
];
const frameTexts: FrameTexts = {
  navigation: "Sections",
  toggleSidebar: "Toggle sidebar",
  skipToContent: "Skip to content",
};
const loadTexts: LoadTexts = { loading: "Loading…", retry: "Try again" };

const info = shallowRef<LoadState<AppInfo>>({ status: "pending" });
const loading = shallowRef(false);

const load = async (): Promise<void> => {
  loading.value = true;
  try {
    info.value = { status: "success", data: await invoke<AppInfo>("app_info") };
  } catch {
    info.value = { status: "error" };
  } finally {
    loading.value = false;
  }
};
onMounted(() => void load());

const text = (value: string) => ({ text: value, form: "text" }) as const;
const fields = computed<readonly ShownField[]>(() => {
  if (info.value.status !== "success") {
    return [];
  }
  const { productName, identifier, version } = info.value.data;
  return [
    { id: "name", label: "Name", value: text(productName) },
    { id: "identifier", label: "Identifier", value: text(identifier) },
    { id: "version", label: "Version", value: text(version) },
  ];
});
</script>

<template>
  <!-- `brand-name` is the name of your app. -->
  <AppFrame brand-name="My App" :groups="groups" current="about" :texts="frameTexts">
    <ScreenHeader title="About" />
    <FieldsBlock v-if="info.status === 'success'" :fields="fields" />
    <LoadNotice
      v-else
      :loading="loading"
      :failed="info.status === 'error'"
      message="The app could not be read."
      :texts="loadTexts"
      @retry="load"
    />
  </AppFrame>
</template>
<!-- #endregion app -->
