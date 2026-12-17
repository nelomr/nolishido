<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<script setup lang="ts">
defineProps<{
  productName: string;
  version: string;
  identifier: string;
}>();
</script>

<template>
  <div>
    <h1>{{ productName }}</h1>
    <dl>
      <dt>Version</dt>
      <dd>{{ version }}</dd>
      <dt>Identifier</dt>
      <dd>{{ identifier }}</dd>
    </dl>
  </div>
</template>
