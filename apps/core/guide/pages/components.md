<script setup lang="ts">
import FormExample from "../examples/form.vue";
import NoticeExample from "../examples/notice.vue";
import ValuesExample from "../examples/values.vue";
</script>

# Use the components

This page puts `@nolishido/ui` in a Vue app and shows three examples.

```sh
pnpm add @nolishido/ui
```

The package ships its sources, so your app needs Vite with its Vue plugin, and Vue 3.5 or later. [What an app needs](https://github.com/nelomr/nolishido/blob/main/packages/core/ui/README.md#what-an-app-needs) has the rest.

Import the stylesheet once, in the entry of your app:

<<< ../examples/app/main.ts#stylesheet

The components have a light theme only, and no words of their own: every text comes from your app.

Save an example as a `.vue` file and use it inside your page or `AppFrame`; the space between the parts is up to your app.

The examples have the colours that the package gives to your app.

## A form

<div class="vp-raw">
  <FormExample />
</div>

<<< ../examples/form.vue#example

## A notice

<div class="vp-raw">
  <NoticeExample />
</div>

<<< ../examples/notice.vue#example

## Values with their names

<div class="vp-raw">
  <ValuesExample />
</div>

<<< ../examples/values.vue#example

## Change a colour or one part

To change a colour everywhere, set its token again in your own stylesheet:

```css
:root {
  --color-accent: #7a2e5d;
  --color-accent-strong: #5c2246;
}
```

To change one part, give it a class. The styles of the components are in a cascade layer, so a plain rule of yours wins. [Restyle a part](https://github.com/nelomr/nolishido/blob/main/packages/core/ui/README.md#restyle-a-part) says where the class goes, and [`tokens.css`](https://github.com/nelomr/nolishido/blob/main/packages/core/ui/src/styles/tokens.css) lists every token.

The [README](https://github.com/nelomr/nolishido/blob/main/packages/core/ui/README.md) has every component and its props, among them the [frame of a window](https://github.com/nelomr/nolishido/blob/main/packages/core/ui/README.md#the-frame-of-a-window) that [Build an app](/app) uses.
