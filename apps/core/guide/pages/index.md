<script setup lang="ts">
import { AppButton } from "@nolishido/ui";
import { ref } from "vue";

const presses = ref(0);
</script>

# Nolishido Core

A button of `@nolishido/ui`, drawn by this page.

<AppButton :label="`Pressed ${presses} times`" @click="presses += 1" />

[Get started](/start)
