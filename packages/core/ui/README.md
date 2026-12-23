# @nolishido/ui

[![npm](https://img.shields.io/npm/v/@nolishido/ui?style=flat-square)](https://www.npmjs.com/package/@nolishido/ui)
[![Licence](https://img.shields.io/npm/l/@nolishido/ui?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)

## What it is

The presentational side of Nolishido apps: the visual values every screen is drawn with and Vue
components built on them. The package holds the design tokens, the base styles, the two fonts the tokens
name, a first set of components and the frame of a window with its sidebar.

Versions are 0.x: the public API may break in a minor release. The stylesheet and the components come with
the first release after 0.4.0.

## Install

```sh
pnpm add @nolishido/ui
```

## What an app needs

The package ships its sources, not a build, and is ESM only. An app needs:

- Vite with `@vitejs/plugin-vue`.
- Vue 3.5 or later (`vue` is a peer dependency). The tests run with 3.5.48.
- The usual `*.vue` module declaration and, for its type check, `allowImportingTsExtensions`.

That declaration types every component the same, so an app gets no types for the props of a component.

## Components

```vue
<script setup lang="ts">
import { AppButton, FieldRow, ScreenHeader, TextInput } from "@nolishido/ui";
import { ref } from "vue";

const name = ref("");
</script>

<template>
  <ScreenHeader title="About" />
  <dl>
    <FieldRow label="Version" value="0.5.0" />
    <FieldRow label="Identifier" value="com.example.app" machine />
  </dl>
  <TextInput v-model="name" label="Name" hint="As it is written on the card" />
  <AppButton label="Save" variant="primary" />
</template>
```

Every text comes from the app: the components have no wording of their own. A text is shown literally,
markup included, and in its own direction, so a text written from right to left does not move what is
around it. Components carry their own styles; the [stylesheet](#stylesheet) gives them the tokens they use.

### `AppIcon`

One icon, hidden from assistive technology: say what it means in a text or in the name of its control.

| Prop   | Type             | Default  |
| ------ | ---------------- | -------- |
| `name` | `IconName`       | required |
| `size` | `16 \| 20 \| 24` | `20`     |

`IconName` is `"info"`, `"chevron-down"`, `"panel-left-close"` or `"panel-left-open"`.

### `AppButton`

A native button, named by its label.

| Prop       | Type                   | Default       |
| ---------- | ---------------------- | ------------- |
| `label`    | `string`               | required      |
| `variant`  | `ButtonVariant`        | `"secondary"` |
| `icon`     | `IconName`             | none          |
| `type`     | `"button" \| "submit"` | `"button"`    |
| `disabled` | `boolean`              | `false`       |

`ButtonVariant` is `"primary"`, `"secondary"` or `"quiet"`. Event: `click`, with the `MouseEvent`.

### `TextInput`

A field with a visible label. The hint and the error describe it, and an error that arrives later is
announced without moving the focus. The field takes the direction of what is typed.

| Prop         | Type      | Default  |
| ------------ | --------- | -------- |
| `modelValue` | `string`  | required |
| `label`      | `string`  | required |
| `hint`       | `string`  | none     |
| `error`      | `string`  | none     |
| `disabled`   | `boolean` | `false`  |

Event: `update:modelValue`, with the new `string`, so `v-model` works. Other attributes, such as
`placeholder` or `name`, go to the `input`. The field sets `id`, `dir`, `aria-invalid` and
`aria-describedby` itself: an app does not pass them.

### `FieldRow`

A label and its value, as a `dt` and a `dd`. Write the `dl` around the rows yourself. A long value breaks
into more lines.

| Prop      | Type      | Default  |
| --------- | --------- | -------- |
| `label`   | `string`  | required |
| `value`   | `string`  | required |
| `machine` | `boolean` | `false`  |

With `machine`, the value is in a `code` and the monospaced font: for addresses, ids and paths.

### `ScreenHeader`

The first-level heading of a screen. Use one on each screen.

| Prop    | Type     | Default  |
| ------- | -------- | -------- |
| `title` | `string` | required |

A line 1 px high closes the title, across the content. It is decoration, and forced colours leave it out.
It is the lower half of a box 2 px high: an app can give it another shape by setting `--screen-rule-clip`,
a `clip-path` whose default is `inset(50% 0 0)`, on the root. Nothing else moves when it does.

### `LoadNotice`

What a screen says about a load: that it runs, or that it failed, with a button to try again. Draw it beside
the data while there is none, and above the old data after a refresh that failed, with a text of its own.

```vue
<dl v-if="state.status === 'success'">…</dl>
<LoadNotice
  v-else
  :loading="loading"
  :failed="state.status === 'error'"
  message="The list could not be read."
  :texts="{ loading: 'Loading…', retry: 'Try again' }"
  @retry="refresh()"
/>
```

| Prop      | Type        | Holds                                         |
| --------- | ----------- | --------------------------------------------- |
| `loading` | `boolean`   | A load runs, the first or a new try           |
| `failed`  | `boolean`   | The last load that ended has failed           |
| `message` | `string`    | What to say when it failed                    |
| `texts`   | `LoadTexts` | The texts that every notice of one app shares |

All four are required. Event: `retry`.

```ts
interface LoadTexts {
  readonly loading: string;
  readonly retry: string;
}
type LoadState<Value> =
  | { readonly status: "pending" }
  | { readonly status: "error" }
  | { readonly status: "success"; readonly data: Value };
```

`LoadState` is what a screen knows of its data, with the names of Pinia Colada. Its `error` holds no data: a
screen that keeps the old data after a failed refresh passes it in a prop of its own.

- The message is an alert and the running load a status. Both places are there from the start, so that
  a screen reader announces what arrives in them.
- The text of a running load shows after half a second, so a short load does not flash it.
- The button stays, and can be used, while a new try runs. The app decides what a second press does.
- If the notice goes away while it has the keyboard focus, the focus moves to the `main` around it if that
  can take the focus (`tabindex="-1"`), as that of `AppFrame`. Otherwise nothing happens.
- A load that is switched off neither runs nor fails, so the notice says nothing: say what the screen
  waits for instead.

Not checked: screen readers, and Windows (WebView2, a high contrast theme).

## The frame of a window

`AppFrame` is the layout of a window: a sidebar to move between screens and the content next to it. It
takes the whole height of the page, so use one, at the root of the app.

```vue
<script setup lang="ts">
import { AppFrame, ScreenHeader, type FrameTexts, type SidebarGroup } from "@nolishido/ui";

const groups: readonly SidebarGroup[] = [
  {
    id: "system",
    label: "System",
    items: [{ id: "about", label: "About", icon: "info", href: "#about" }],
  },
];
const texts: FrameTexts = {
  navigation: "Sections",
  toggleSidebar: "Toggle sidebar",
  skipToContent: "Skip to content",
};
</script>

<template>
  <AppFrame brand-name="Example Station" :groups="groups" current="about" :texts="texts">
    <ScreenHeader title="About" />
  </AppFrame>
</template>
```

| Prop        | Type                      | Holds                                             |
| ----------- | ------------------------- | ------------------------------------------------- |
| `brandName` | `string`                  | The name of the app, atop the sidebar             |
| `groups`    | `readonly SidebarGroup[]` | The groups and their items, in order              |
| `current`   | `string`                  | The `id` of the item of the screen                |
| `texts`     | `FrameTexts`              | Names for assistive technology and for the button |

All four are required. Slots: the default one is the content, in the `main` of the page, and
`brand-mark`, optional, is the mark of the app. The package has no mark of its own: what the slot gives is
drawn at 24 px on a white tile, hidden from assistive technology, so the name stays the name of the app.

Two more optional slots are places for a drawing of the app. The package draws nothing in them.

| Slot           | Box                                                                                            |
| -------------- | ---------------------------------------------------------------------------------------------- |
| `sidebar-edge` | Along the right side of the sidebar, 16 px wide and as high as the sidebar. It does not scroll |
| `current-mark` | From the current item to the border of the sidebar, 15 px, as high as the item. It scrolls     |

What they hold is decoration: it is hidden from assistive technology and takes no pointer. The drawing
of `sidebar-edge` lies under the brand, the button, the list and the tooltip. A drawing may be higher than
the box of `current-mark`; the list cuts what passes its right side. With forced colours neither is shown,
and the right side of the sidebar is one plain line.

```ts
interface SidebarItem {
  readonly id: string;
  readonly label: string;
  readonly icon: IconName;
  readonly href: `#${string}`;
}
interface SidebarGroup {
  readonly id: string;
  readonly label: string;
  readonly items: readonly SidebarItem[];
}
interface FrameTexts {
  readonly navigation: string;
  readonly toggleSidebar: string;
  readonly skipToContent: string;
}
```

The `id` of an item is unique in the whole sidebar, not only in its group. Each item is a link. Its address is inside the page, and it comes from the app itself, never from a pack
or an API: Vue does not filter the scheme of an address.

### What the sidebar does

- From 728 px of window width on, it is expanded, with a button that collapses it to its icons and expands
  it again. The choice lasts while the app runs.
- Under 728 px it is collapsed, with no button. The content column is 428 px wide or more from a window of
  640 px on, also with a scroll bar that takes room.
- A group folds and unfolds by its title. A collapsed sidebar shows the items of every group, and the fold
  comes back when it is expanded.
- A collapsed sidebar shows the name of an item in a tooltip, under the pointer or with the keyboard focus;
  the button has one in both states. Escape dismisses it.
- With more items than fit, the list scrolls, and the name of the app and the button stay in place.
- When a change hides the control that has the keyboard focus, the focus moves to the nearest one that
  stands for it.

A link that shows with the first press of Tab takes the focus to the content, and does not change the
address of the page.

The frame reads the width of the window as soon as it is drawn, so it does not render on a server.

Pages laid out from right to left are not supported yet.

Not checked: Windows (WebView2, a high contrast theme, Narrator), Firefox, macOS 13.3, the oldest version
the apps run on, and screen readers.

## Stylesheet

Import it once, in the entry of the app:

```ts
import "@nolishido/ui/styles.css";
```

It sets the tokens on the root of the page and adds a small base: box sizing, text, links, headings,
the focus ring, selection and the margin of `dl`. The theme is light only, also on a system set to dark.
With reduced motion, the durations are zero.

## Fonts

The stylesheet loads Atkinson Hyperlegible Next and Atkinson Hyperlegible Mono from files of the package,
never from the network. A letter that they do not have, such as one of the Arabic or Japanese scripts, is
drawn with the fonts listed after them in `--font-sans` and `--font-mono`, and in the end with a font of the
system.

## Tokens

Tokens are CSS custom properties. An app changes one by setting it again on the root. The full list,
with what each is for, is in
[`tokens.css`](https://github.com/nelomr/nolishido/blob/main/packages/core/ui/src/styles/tokens.css).

| Group              | Examples                                                   |
| ------------------ | ---------------------------------------------------------- |
| Colour             | `--color-ink`, `--color-surface`, `--color-accent`         |
| Type               | `--font-sans`, `--text-md`, `--leading-ui`                 |
| Spacing and radius | `--space-4`, `--radius-control`                            |
| Controls and icons | `--control-height`, `--target-min`, `--icon-20`            |
| Elevation          | `--elevation-1`, `--elevation-2`                           |
| Motion             | `--duration-state`, `--ease-state`                         |
| Sidebar and focus  | `--sidebar-width`, `--focus-ring-width`, `--layer-sidebar` |
| Screen title       | `--screen-rule-clip`                                       |

### What a pack may change

The theme of a pack (a signed add-on for one field of work) may change these ten:

- `--color-sidebar`, `--color-sidebar-hover`, `--color-sidebar-active-ink`, `--color-sidebar-tick`
- `--color-accent`, `--color-accent-strong`, `--color-accent-tint`
- `--color-ground`, `--color-shell`
- `--radius-control`

All other tokens stay as they are. This is the rule for themes; the package does not enforce it.

## Stability

See the [semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) and the
[changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Links

- [Repository](https://github.com/nelomr/nolishido)
- [Frontend architecture](https://github.com/nelomr/nolishido/blob/main/docs/architecture/frontend.md)
- [Contributing](https://github.com/nelomr/nolishido/blob/main/CONTRIBUTING.md): pull requests are not accepted.
- [Security](https://github.com/nelomr/nolishido/blob/main/SECURITY.md): how to report a vulnerability.

## Licence

[MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE); see also
[NOTICE](https://github.com/nelomr/nolishido/blob/main/NOTICE).

The fonts (OFL-1.1) and the icons (ISC, and MIT for those derived from Feather) are not under the MPL: see
[THIRD-PARTY-NOTICES.md](https://github.com/nelomr/nolishido/blob/main/packages/core/ui/THIRD-PARTY-NOTICES.md).
