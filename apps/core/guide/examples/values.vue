<!--
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
-->

<!-- #region example -->
<script setup lang="ts">
import { FieldsBlock } from "@nolishido/ui";
import type { ShownField } from "@nolishido/ui";

const fields: readonly ShownField[] = [
  { id: "branch", label: "Branch", value: { text: "Old town", form: "text" } },
  { id: "loans", label: "Books on loan", value: { text: "3", form: "number" } },
  { id: "due", label: "Due back by", value: { text: "not set", form: "missing" } },
];
</script>

<template>
  <FieldsBlock :fields="fields" />
</template>
<!-- #endregion example -->
