# @nolishido/ui

[![npm](https://img.shields.io/npm/v/@nolishido/ui?style=flat-square)](https://www.npmjs.com/package/@nolishido/ui)
[![Licence](https://img.shields.io/npm/l/@nolishido/ui?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)

## What it is

The presentational side of Nolishido apps: the visual values every screen is drawn with and Vue
components built on them. The package holds the design tokens, the base styles, the two fonts the tokens
name, a first set of components, three blocks that draw data and the frame of a window with its sidebar.

Versions are 0.x: the public API may break in a minor release. The controls of a form, `FieldGrid`,
`AppNotice`, `StatusBadge` and the cascade layers come with 0.6.0; `NamedValue`, `PageFoot` and the button
of a `FieldRow` with 0.6.4.

## Install

```sh
pnpm add @nolishido/ui
```

## What an app needs

The package ships its sources, not a build, and is ESM only. It also ships type declarations made from them,
so an editor and `vue-tsc` know the props, events, slots and exposed methods of each component, with what
each prop is for. An app needs:

- Vite with `@vitejs/plugin-vue`.
- Vue 3.5 or later (`vue` is a peer dependency). The tests run with 3.5.48.

For its type check, `moduleResolution` has to be `bundler`: with `nodenext` the declarations do not resolve.
A prop that a component does not have is an error only with `strictTemplates` in `vueCompilerOptions`;
without it Vue takes it as an attribute.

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
An optional prop can be given `undefined`, and an empty string counts as not given. A `lang` prop, such as
`labelLang`, is for a text of data in another language than the page.

### Focus

`AppButton`, `TextInput`, `TextArea`, `NamedValue`, `AppNotice` and `ScreenHeader` expose `focus()`. The package exports
no type for it, so write the one you need:

```ts
const field = useTemplateRef<{ focus(): void }>("field");
field.value?.focus();
```

`TextInput` and `TextArea` also expose `select()`, which gives the focus and selects the text of the field, for
a value that is edited in its place.

### `AppIcon`

One icon, hidden from assistive technology: say what it means in a text or in the name of its control.

| Prop   | Type             | Default  |
| ------ | ---------------- | -------- |
| `name` | `IconName`       | required |
| `size` | `16 \| 20 \| 24` | `20`     |

`IconName` is `"check"`, `"info"`, `"chevron-down"`, `"chevron-up"`, `"chevrons-up-down"`,
`"panel-left-close"` or `"panel-left-open"`.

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
Exposed: `focus()`.

The button is as wide as its label and never wider than its place, also in a flex column or a grid cell; a long
label breaks into more lines. To make it fill its place, give it a class with `width: 100%`.

### `TextInput`

A field of one line. The unit, the hint and the error describe it, and an error that arrives later is
announced without moving the focus. The hint is under the field, or one press away. The field takes the
direction of what is typed.

| Prop         | Type      | Default  | Holds                                                     |
| ------------ | --------- | -------- | --------------------------------------------------------- |
| `modelValue` | `string`  | required | The text in the field                                     |
| `label`      | `string`  | none     | The name of the field, seen over it                       |
| `labelLang`  | `string`  | none     | The language of the label                                 |
| `labelAfter` | `string`  | none     | Words of the app after the label, part of the name        |
| `labelledBy` | `string`  | none     | The `id` of an element on the screen that names the field |
| `unit`       | `string`  | none     | What the value is counted in, seen after the field        |
| `size`       | `"short"` | none     | The value takes little room, such as an amount            |
| `hint`       | `string`  | none     | What to write, or an example, under the field             |
| `hintLang`   | `string`  | none     | The language of the hint                                  |
| `hintLead`   | `string`  | none     | Words of the app before the hint; not drawn alone         |
| `hintAfter`  | `string`  | none     | Words of the app after the hint; drawn also with no hint  |
| `hintLabel`  | `string`  | none     | The name of the button that shows the hint                |
| `error`      | `string`  | none     | What is wrong with the value                              |
| `disabled`   | `boolean` | `false`  | True while it cannot be written in                        |

Event: `update:modelValue`, with the new `string`, so `v-model` works. Exposed: `focus()` and `select()`.

With `hintLabel` the hint is not under the field. A button of that name, after the label, shows it, and
`hintLead` and `hintAfter` go with it; with neither `hint` nor `hintAfter` there is no button. The hint
describes the field also while it is closed. A press, Enter or Space opens and closes it, and so does a
pointer that rests on the button or leaves it, unless it was pressed. What is in use stays open: after a
press, a selection or the focus inside a help that the pointer opened, it closes as one that was pressed.
Escape, which then goes no further, a press elsewhere and a focus that leaves close it. One help is open at a
time. It opens under the field, or over it when there is no room under, and scrolls inside itself when the
window is short. It is as wide as its words, up to 20rem and the width of the field. Under the field of a
row, or of a place in no row, that is under 28rem wide, it takes the whole width of the field. In no field or
row, it keeps 16 px from the sides of the window. With `labelledBy` the button is after the field, and the
help opens beside it when there is room: from right to left, at the left of the button. The sign of the
button grows with the text.

The field is as wide as its place, up to 28rem, or 10rem with `size="short"`. A value longer than its
field ends with an ellipsis while it is not being written in.

```vue
<TextInput
  v-model="shelfMark"
  label="Shelf mark"
  label-after="(optional)"
  hint="Three letters and four figures, such as ABC 1234"
  hint-label="What to write"
/>
```

`labelAfter` is drawn inside the label, lighter than it, and has no `lang` of the label. It is not drawn
with `labelledBy`.

The optional slot `hint` takes the place of the words of `hint`, under the field or in the help, for a
sentence with parts of its own, as `error` does; with no `hint` it is not drawn.

The optional slot `error` takes the place of the words of `error`, inside the same element, for a sentence
with parts of its own, such as a name in another language. The string has to carry the same words, since it
is what decides that something is said: with no `error`, the slot is not drawn and the field is not marked.
The package puts no `bdi` around the slot, so isolate each name of data in it.

A field is named by `label`, by `labelledBy` or by the `labelFor` of its `FieldRow`: with none it has no
name. `labelledBy` wins over `label`, and then no label is drawn. The button of a help is described by the
label, or by `labelledBy`, which a field with a help in a row needs also when `labelFor` names it. A press on
the element it points at does not take the focus to the field, as a press on a label does.

Other attributes, such as `placeholder`, `name` or `class`, go to the `input`, and so does an `id` of the
app, so that a label of the app can name the field. The field sets `dir`, `aria-invalid` and
`aria-describedby` itself, and `aria-labelledby` with `labelledBy`: an app does not pass them.

```vue
<script setup lang="ts">
import { FieldRow, TextInput } from "@nolishido/ui";
import { ref } from "vue";

const days = ref("14");
</script>

<template>
  <dl>
    <FieldRow v-slot="{ labelId }" label="Loan">
      <TextInput v-model="days" :labelled-by="labelId" unit="days" hint="21" hint-lead="Example:" />
    </FieldRow>
  </dl>
</template>
```

### `TextArea`

A field of several lines. It is as high as a button with one line, and grows with its text up to eight
lines. Where the system has no CSS `field-sizing`, it does not grow by itself, and a person can make it
taller.

| Prop         | Type      | Default  | Holds                                             |
| ------------ | --------- | -------- | ------------------------------------------------- |
| `modelValue` | `string`  | required | The text in the field                             |
| `label`      | `string`  | required | The name of the field, seen over it               |
| `labelLang`  | `string`  | none     | The language of the label                         |
| `hint`       | `string`  | none     | What to write, or an example, under the field     |
| `hintLang`   | `string`  | none     | The language of the hint                          |
| `hintLead`   | `string`  | none     | Words of the app before the hint; not drawn alone |
| `error`      | `string`  | none     | What is wrong with the text                       |
| `disabled`   | `boolean` | `false`  | True while it cannot be written in                |

Event: `update:modelValue`, with the new `string`. Exposed: `focus()` and `select()`. Other attributes,
`class` included, go to the `textarea`. The field sets `id`, `rows`, `dir`, `aria-invalid` and
`aria-describedby` itself.

It handles no key. An app that sends with Enter looks first at whether a text is being composed:

```vue
<script setup lang="ts">
import { TextArea } from "@nolishido/ui";
import { ref } from "vue";

const question = ref("");

const send = (event: KeyboardEvent): void => {
  // Some WebKit versions send the Enter that accepts a composed word after the composition ends, with
  // `isComposing` false and `keyCode` 229: https://bugs.webkit.org/show_bug.cgi?id=165004
  if (event.isComposing || event.keyCode === 229) {
    return;
  }
  event.preventDefault();
  // Send `question.value`.
};
</script>

<template>
  <TextArea v-model="question" label="Question" @keydown.enter.exact="send" />
</template>
```

### `SelectField`

A select with a list of its own, in which each option can have a line that says more about it.

| Prop          | Type                      | Default  | Holds                                                |
| ------------- | ------------------------- | -------- | ---------------------------------------------------- |
| `modelValue`  | `string`                  | required | The `id` of the chosen option                        |
| `label`       | `string`                  | required | The name of the select                               |
| `options`     | `readonly SelectOption[]` | required | What can be chosen, in the order it is listed        |
| `labelBeside` | `boolean`                 | `false`  | The name before the control, or over it with no room |

Event: `update:modelValue`, with the `id`, only when another option that can be chosen is picked. No
method is exposed. It has no `disabled`, `hint` or `error`. Its list can open under the foot of a
`PageFoot`.

```ts
interface SelectOption {
  readonly id: string;
  readonly label: string;
  readonly lang?: string | undefined;
  readonly note?: string | undefined;
  readonly noteLang?: string | undefined;
  readonly noteLead?: string | undefined;
  readonly disabled?: boolean | undefined;
}
```

```vue
<script setup lang="ts">
import { SelectField, type SelectOption } from "@nolishido/ui";
import { ref } from "vue";

const branch = ref("central");
const branches: readonly SelectOption[] = [
  { id: "central", label: "Central library" },
  { id: "harbour", label: "Harbour branch", note: "Closed for works", disabled: true },
];
</script>

<template>
  <SelectField v-model="branch" label="Pick up at" :options="branches" label-beside />
</template>
```

- An `id` is used once in the list. `noteLead` is words of the app before a note, and is not drawn alone.
- An option with `disabled` is listed and cannot be chosen; say why in its `note`.
- With a `modelValue` that no option has, the control is empty. With no options it keeps the focus and does
  not open.
- Its list is as wide as its longest option, up to the room that the window has beside the control.
- Attributes, `class` included, go to the control, not to the element around the name and the control. The
  component sets its role, `tabindex` and the ARIA attributes of a combobox itself. It is as wide as its
  place.
- It is not a native control: a form gets nothing from it. Read the value from `modelValue`.

With `labelBeside`, the name goes over the control when the control would have less than
`--select-beside-min` (`10rem`). It is a token. A class of the select goes to the control and does not change
it, so set it on what holds the select:

```css
.pick-up-place {
  --select-beside-min: 13rem;
}
```

With the keyboard, Down, Up, Enter, Space, F4, Home, End or a typed character open the list. In it, the
arrows, Home, End, Page Up and Page Down move; typing finds an option by how it begins; Enter, Space,
Alt and Up, or Tab choose; Escape closes with no change. Leaving the control closes the list and chooses
nothing.

### `FieldGrid`

**Deprecated:** it still works, and it is to go. Use `FieldRow`, which gives each value a line of its own.

Fields side by side. Their boxes start at the same line, and so does what is under them, also when one name
takes more lines than the name beside it; a shorter name sits next to its box. It has no prop and no event:
its default slot holds the fields.

```vue
<FieldGrid>
  <TextInput v-model="title" label="Title" />
  <TextInput v-model="author" label="Author, as written on the cover" hint="Family name first" />
  <SelectField v-model="branch" label="Pick up at" :options="branches" />
</FieldGrid>
```

There are as many columns as fit at the least width of a column, and a field is never wider than the most.
With no room for two, there is one column. A class sets both widths:

| Property           | Default | Holds                       |
| ------------------ | ------- | --------------------------- |
| `--field-grid-min` | `15rem` | The least width of a column |
| `--field-grid-max` | `20rem` | The most width of a field   |

```css
.short-fields {
  --field-grid-min: 10rem;
  --field-grid-max: 12rem;
}
```

- Put only fields in it, as its direct children: each one takes two rows of the grid. A field inside an
  element of the app is not lined up.
- It is for `TextInput`, `TextArea` and `SelectField` with their name over the box, not for a field named by
  `labelledBy`. In it, `labelBeside` of a `SelectField` does nothing.
- With no CSS `subgrid`, the fields are in the same columns, and each one is laid out by itself.

### `RadioList`

One choice among options that are all in sight, as native radios in a `fieldset`, alone or in groups. An
option has no box: the chosen one is on a tinted ground, and the radio is in line with the text around the
list, so the rows reach a little out at each side.

The second line of an option is beside its title. The titles that have one take a column of 18rem, so that
those lines begin at one place. With less than 14rem beside the column, the second line goes under its title,
and the title takes the whole row. A list as wide as its content asks for those 14rem, so its second lines
are beside when there is room for them.

| Prop         | Type                    | Default  | Holds                           |
| ------------ | ----------------------- | -------- | ------------------------------- |
| `modelValue` | `string`                | required | The `id` of the chosen option   |
| `legend`     | `string`                | required | What is being chosen            |
| `groups`     | `readonly RadioGroup[]` | required | The options, under their groups |

Event: `update:modelValue`, with the `id`. No method is exposed.

A class on the list sets the width of the column of titles, `--radio-list-title-width` (`18rem`):

```css
.long-titles {
  --radio-list-title-width: 25rem;
}
```

```ts
interface RadioGroup {
  readonly label?: string | undefined;
  readonly lang?: string | undefined;
  readonly options: readonly RadioOption[];
}
interface RadioOption {
  readonly id: string;
  readonly label: string;
  readonly lang?: string | undefined;
  readonly note?: string | undefined;
  readonly noteLang?: string | undefined;
  readonly noteLead?: string | undefined;
  readonly badge?: string | undefined;
}
```

```vue
<script setup lang="ts">
import { RadioList, type RadioGroup } from "@nolishido/ui";
import { ref } from "vue";

const copy = ref("first");
const copies: readonly RadioGroup[] = [
  {
    label: "On the shelf",
    options: [
      { id: "first", label: "First copy", note: "Second floor", badge: "Free" },
      { id: "second", label: "Second copy" },
    ],
  },
];
</script>

<template>
  <RadioList v-model="copy" legend="Copy" :groups="copies" />
</template>
```

An `id` is used once in the whole list. A group with no `label` is not set apart for a screen reader. The
marked radio follows `modelValue`: an app that keeps its value refuses the choice. A form gets no useful
name from the radios: read the value from `modelValue`.

### `AppNotice`

A message about what happened. An `error` notice is an alert, and the others are a status, so what arrives
in them is announced.

| Prop    | Type         | Default  | Holds                        |
| ------- | ------------ | -------- | ---------------------------- |
| `tone`  | `NoticeTone` | required | How much it asks of a person |
| `title` | `string`     | none     | What happened, in one line   |
| `text`  | `string`     | none     | What happened, or what to do |

`NoticeTone` is `"neutral"`, `"warning"` or `"error"`. Exposed: `focus()`.

The box is as wide as what it says and never wider than its place; a longer text goes on in more lines. A
class of the app with a `max-width` sets a most.

```vue
<AppNotice tone="warning" title="Due tomorrow" text="Return or renew the book." />
```

The optional slot `text` takes the place of the words of `text`, inside the same element. An app uses it to
mark a name in another language with its `lang` and its direction; the package puts no `bdi` around the slot.

```vue
<AppNotice tone="warning" text="The branch “Bibliothèque” is closed today.">
  <template #text>The branch “<bdi lang="fr">Bibliothèque</bdi>” is closed today.</template>
</AppNotice>
```

The string has to carry the same words, since it is what decides that something is said: with no `text`, the
slot is not drawn and opens no notice.

The default slot is drawn after the words, for what words cannot say, such as a [block](#blocks). The first of
title, text and slot names the box, and the others describe it. A slot that draws nothing is as no slot.

```vue
<AppNotice tone="warning" title="Stopped by your limit">
  <TextBlock
    :lines="[{ kind: 'sentence', pieces: [{ kind: 'words', text: '3 books are over your limit' }] }]"
  />
</AppNotice>
```

With no title, no text and nothing in the slot, nothing is shown. Keep the component there and give it the
text later, so that a screen reader announces it. `focus()` does nothing with nothing shown; after giving
something, wait for `nextTick`.
An `error` notice is announced by itself, so an app does not also take the focus to it.

### `StatusBadge`

A state in a few words, to show beside what has it. It is plain text, with no role and no focus.

| Prop    | Type     | Default  |
| ------- | -------- | -------- |
| `label` | `string` | required |

```vue
<StatusBadge label="On loan" />
```

### `FieldRow`

A label and its value, as a `dt` and a `dd`. Write the `dl` around the rows yourself. A long value breaks
into more lines.

| Prop         | Type      | Default  | Holds                              |
| ------------ | --------- | -------- | ---------------------------------- |
| `label`      | `string`  | required | The term of the row                |
| `labelLang`  | `string`  | none     | The language of the label          |
| `labelAfter` | `string`  | none     | Words of the app after the label   |
| `value`      | `string`  | none     | The value as text                  |
| `machine`    | `boolean` | `false`  | The value is in the monospace font |
| `labelFor`   | `string`  | none     | The `id` of the field of the row   |

With `machine`, the value is in a `code`: for addresses, ids and paths.

The default slot takes the place of the value, and then `value` and `machine` are not used. It gets
`{ labelId: string }`, the `id` of the `dt`: give it to `labelledBy` of a `TextInput`, or to
`aria-describedby` of a button, to say which row it is.

```vue
<FieldRow v-slot="{ labelId }" label="Card">
  <AppButton label="Copy" :aria-describedby="labelId" />
</FieldRow>
```

`labelAfter` is words of the app after the name, such as that the field can be left empty. As in
`TextInput`, it is part of the name and has no `lang` of the label.

With `labelFor`, the label is a `label` of that field: it names it, and a press on it gives it the focus.
The `action` slot holds a button at the end of the row, and gets `labelId` too.

```vue
<FieldRow v-slot="{ labelId }" label="Shelf" label-for="shelf">
  <TextInput id="shelf" v-model="shelf" :labelled-by="labelId" size="short" />
</FieldRow>
<FieldRow label="Branch" value="Old town">
  <template #action="{ labelId }">
    <AppButton label="Change" variant="quiet" :aria-describedby="labelId" />
  </template>
</FieldRow>
```

An app sets the sizes of its rows with these tokens, on the list or on the root:

| Token                      | With none           | Holds                                     |
| -------------------------- | ------------------- | ----------------------------------------- |
| `--field-row-name-width`   | from 8rem to 13rem  | The width of the names                    |
| `--field-row-value-width`  | what is left        | The most width of a value                 |
| `--field-row-action-width` | `3.5rem`            | The least width of the column of a button |
| `--field-row-step`         | as high as its text | The height of a row of one line           |

Under 28rem of its own width, the value goes under the label, and the button stays at the end of the line of
the label. A row takes its width from its place, so the
`dl` needs one: in a place that is as wide as its content, the row has no width.

### `NamedValue`

A value that is known by a name, such as a long identifier. The name is a button that opens the whole value,
a line of the app and a button that copies the value. It opens and closes as a help does, and what is in use
stays open too. In no row or field, what it opens keeps 16 px from the sides of the window.

| Prop          | Type     | Default  | Holds                                          |
| ------------- | -------- | -------- | ---------------------------------------------- |
| `name`        | `string` | required | What the value is known by                     |
| `value`       | `string` | required | The whole value                                |
| `label`       | `string` | required | The whole name of the button that opens it     |
| `copyLabel`   | `string` | required | The name of the button that copies it          |
| `copiedLabel` | `string` | required | What that button says once the value is copied |
| `valueLang`   | `string` | none     | The language of the value                      |

The default slot is the line. If the value cannot be copied, it is selected. Exposed: `focus()`.

```vue
<NamedValue
  name="Atlas"
  value="catalogue.9f2c4e8a1b7d3f60"
  label="Atlas, show its whole value"
  copy-label="Copy"
  copied-label="Copied"
>
  The library calls it “Atlas”.
</NamedValue>
```

### `PageFoot`

What closes a page, such as its main button. It stays at the foot of the window while the page goes on under
it. While something is left below, a button says so and scrolls half a window.

| Prop        | Type     | Default  | Holds                               |
| ----------- | -------- | -------- | ----------------------------------- |
| `moreLabel` | `string` | required | The name of the button that goes on |

The default slot holds what closes the page. It is for a page that scrolls with the window, and for one foot
in it. In a window under 30rem high it does not stay. In a window under 34rem wide, its button shows only an
arrow.

What gets the focus is brought over the foot: `--page-foot-room`, 7rem, is kept for it at the foot of the
window. For a foot that is higher, set the token on the root. An app gives this token and no
`scroll-padding` of its own on `html`.

```vue
<PageFoot more-label="More below">
  <AppButton label="Renew" variant="primary" />
</PageFoot>
```

### `ScreenHeader`

The first-level heading of a screen. Use one on each screen.

| Prop          | Type     | Default  | Holds                                                                 |
| ------------- | -------- | -------- | --------------------------------------------------------------------- |
| `title`       | `string` | required | The title, an `h1`                                                    |
| `note`        | `string` | none     | A short line beside the title; describes it                           |
| `describedBy` | `string` | none     | The `id`s of texts on the screen that describe it too, after the note |

The `aside` slot holds a control that goes with the whole screen, at the end of the line of the title.
Exposed: `focus()`, which goes to the title, such as when the screen changes. Other attributes go to the
element around the title, the note and the `aside`, not to the `h1`.

```vue
<ScreenHeader title="Loans" note="Updated every hour">
  <template #aside>
    <AppButton label="Renew all" />
  </template>
</ScreenHeader>
```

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

## Blocks

`TextBlock`, `FieldsBlock` and `TableBlock` draw data as it came: they format, group and order nothing. The app
says what each value is and gives its own words. Under them is one shape of value:

```ts
type ValueForm = "number" | "text" | "missing";
interface ShownValue {
  readonly text: string;
  readonly form: ValueForm;
}
```

A `missing` value holds the words that say that there is none, and is drawn lighter. `dataLang` is the
language of the data, when the app knows it.

### `TextBlock`

Sentences, lists and notes made of pieces: words, and values that keep their own direction.

| Prop       | Type                  | Default  | Holds                                      |
| ---------- | --------------------- | -------- | ------------------------------------------ |
| `lines`    | `readonly TextLine[]` | required | The lines, in the order in which they read |
| `dataLang` | `string`              | none     | The language of the data                   |

```ts
type TextPiece =
  | { readonly kind: "words"; readonly text: string }
  | ({ readonly kind: "value" } & ShownValue);
type TextLine =
  | { readonly kind: "sentence" | "item"; readonly pieces: readonly TextPiece[] }
  | { readonly kind: "note"; readonly text: string };
```

Items that follow one another are one list. Pieces are drawn with nothing between them, so words carry their
own spaces. A note holds words of the app. With no lines nothing is drawn.

Each row of a list has a dot at the side where its line begins. A list of six rows or more, each of 20
characters or less, goes in two columns when both fit. Three tokens change the mark: `--list-indent`
(`1rem`), its room; `--list-mark-size` (`1rem`); and `--list-mark-clip`, its shape, a `clip-path`.

A sign that touches a value stays in its line with it: a bracket that closes after it, a bracket that opens
before it, and a comma, a full stop or a quote that touches no letter nor digit at its other side. A run
such as `...` or `?!` is never parted: a letter or a digit after it keeps all of it out. The value and its
signs are in one `bdi`, so what an app cuts with a `bdi` has the signs in it.

A class on the block sets the size of the sentences, `--text-block-sentence-size` (`var(--text-lg)`). Items
and notes keep their own size.

```css
.large-sentences {
  --text-block-sentence-size: var(--text-xl);
}
```

```vue
<script setup lang="ts">
import { TextBlock, type TextLine } from "@nolishido/ui";

const lines: readonly TextLine[] = [
  {
    kind: "sentence",
    pieces: [
      { kind: "words", text: "Books on loan: " },
      { kind: "value", text: "12", form: "number" },
    ],
  },
  {
    kind: "item",
    pieces: [
      { kind: "words", text: "Atlases: " },
      { kind: "value", text: "3", form: "number" },
    ],
  },
  { kind: "note", text: "Only the first shelves are listed." },
];
</script>

<template>
  <TextBlock :lines="lines" data-lang="en" />
</template>
```

### `FieldsBlock`

Values beside their names, as a list of `FieldRow`.

| Prop       | Type                    | Default  | Holds                                       |
| ---------- | ----------------------- | -------- | ------------------------------------------- |
| `fields`   | `readonly ShownField[]` | required | The fields, in the order in which they read |
| `dataLang` | `string`                | none     | The language of the names and the values    |

```ts
interface ShownField {
  readonly id: string;
  readonly label: string;
  readonly value: ShownValue;
}
```

An `id` is used once in the list. With no fields nothing is drawn. The names and the values take the
`font-size` of a class of the app on the block.

```vue
<script setup lang="ts">
import { FieldsBlock, type ShownField } from "@nolishido/ui";

const fields: readonly ShownField[] = [
  { id: "branch", label: "Branch", value: { text: "Old town", form: "text" } },
  { id: "due", label: "Due back by", value: { text: "not set", form: "missing" } },
];
</script>

<template>
  <FieldsBlock :fields="fields" />
</template>
```

### `TableBlock`

A table of rows and columns. It asks the app for the order and for the rows that it lacks.

| Prop       | Type                     | Default   | Holds                                                |
| ---------- | ------------------------ | --------- | ---------------------------------------------------- |
| `name`     | `string`                 | required  | The name of the table, which is read and not seen    |
| `columns`  | `readonly TableColumn[]` | required  | The columns; the first one names its row             |
| `rows`     | `readonly TableRow[]`    | required  | The rows that are here, next to one another          |
| `texts`    | `TableTexts`             | required  | The words for no rows and for a row that is not here |
| `first`    | `number`                 | `0`       | The place of the first row of `rows`, from 0         |
| `total`    | `TableTotal`             | see below | How many rows there are in all                       |
| `order`    | `TableOrder`             | none      | The order that the rows have                         |
| `dataLang` | `string`                 | none      | The language of the column names and the values      |

```ts
interface TableColumn {
  readonly id: string;
  readonly label: string;
  readonly kind: "text" | "number";
  readonly canOrder?: boolean | undefined;
}
interface TableRow {
  readonly id: string;
  readonly cells: Readonly<Record<string, ShownValue>>;
}
interface TableOrder {
  readonly column: string;
  readonly direction: "ascending" | "descending";
}
interface TableRange {
  readonly first: number;
  readonly count: number;
}
type TableTotal =
  | { readonly kind: "known" | "at-least"; readonly count: number }
  | { readonly kind: "unknown" };
interface TableTexts {
  readonly empty: string;
  readonly waiting: string;
}
```

A column id and a row id are used once each. `cells` holds the values by the id of their column, and a row
with no value for a column has an empty cell. With no `total`, the rows end with the last one that is here.
`at-least` and `unknown` say that there is more to ask for: an app that cannot give more says `known`, with
what it has.

| Event      | Gives        | When                                                              |
| ---------- | ------------ | ----------------------------------------------------------------- |
| `askOrder` | `TableOrder` | The name of a column with `canOrder` is pressed: ascending first  |
| `askRange` | `TableRange` | Rows of a long table that are not here come into sight, or nearly |

The table orders nothing. The app answers `askOrder` with the rows in that order and with `order`, which is
what the table draws; until then it stays as it was. With another order it goes back to its beginning.

```vue
<script setup lang="ts">
import {
  TableBlock,
  type TableColumn,
  type TableOrder,
  type TableRange,
  type TableRow,
} from "@nolishido/ui";
import { ref, shallowRef } from "vue";

const LOANS = 1000;
const columns: readonly TableColumn[] = [
  { id: "title", label: "Title", kind: "text" },
  { id: "number", label: "Loan", kind: "number", canOrder: true },
];

const order = ref<TableOrder>({ column: "number", direction: "ascending" });

// An app reads these from where it keeps them.
const loan = (place: number): TableRow => {
  const number = order.value.direction === "ascending" ? place + 1 : LOANS - place;
  return {
    id: `loan-${number}`,
    cells: {
      title: { text: `Atlas, volume ${number}`, form: "text" },
      number: { text: String(number), form: "number" },
    },
  };
};
const loans = (count: number): readonly TableRow[] =>
  Array.from({ length: count }, (_row, place) => loan(place));

const rows = shallowRef(loans(100));

const reorder = (next: TableOrder): void => {
  order.value = next;
  rows.value = loans(100);
};
// The rows that are here are kept: those still in sight must not go when the next page comes.
const more = ({ first, count }: TableRange): void => {
  rows.value = loans(Math.max(rows.value.length, Math.min(first + count, LOANS)));
};
</script>

<template>
  <TableBlock
    name="Books on loan"
    :columns="columns"
    :rows="rows"
    :total="{ kind: 'known', count: LOANS }"
    :order="order"
    :texts="{ empty: 'No loans yet', waiting: 'Not here yet' }"
    @ask-order="reorder"
    @ask-range="more"
  />
</template>
```

**Whole or long.** Up to 200 rows that are all here, with a `known` total, are drawn whole: find in the page,
copy, print and the table keys of a screen reader reach every row. Any other table is long. It scrolls inside
itself, is as high as `--table-block-height` (32rem) at most, and has at most 100 rows in the page, so those
keys reach only the rows that are there. A row that is not here yet shows a still bar, and `texts.waiting` is
read for it. The columns of a long table keep the widths that the first rows gave them.

```css
.tall-loans {
  --table-block-height: 48rem;
}
```

**Asking for rows.** `askRange` gives whole pages of 100: `first` and `count` are multiples of 100, also for
the last page, when fewer rows are left. Nothing is asked past a `known` total. Pages that are next to one
another are asked as one range, and pages that are apart by an event each. A range next to the rows that are
here is asked at once; after a jump far from them, when the scroll has rested.

Each range is owed once: a page that was asked is not asked again until it has come, with all its rows up to
a `known` total. One that came and went away can be asked again once other rows are in sight. Another order
forgets what was asked. An app that drops a request, or whose page fails, asks for it again itself. `rows`
with `first` should still hold the rows in sight when the new ones come, or those show as not here. An app
that lets pages go keeps those around what is in sight.

Limits:

- Once long, a table stays long while it is in the page, also when fewer rows are given.
- For other data, such as another filter, give the table another `key`: it begins again.
- Browsers cut a very high box, so rows past some 900,000 cannot be reached.
- A `--table-block-height` higher than 100 rows leaves the rest of it blank.

Time taken, in a production build with 8 columns, median of 20:

| Rows                               | Chrome | WebKit |
| ---------------------------------- | ------ | ------ |
| 10, first drawing                  | 43 ms  | 48 ms  |
| 200, first drawing                 | 125 ms | 168 ms |
| 1,000, first drawing               | 64 ms  | 84 ms  |
| 100,000, first drawing             | 70 ms  | 95 ms  |
| 100,000, one step of the scroll    | 7 ms   | 8 ms   |
| 100,000, a jump to a place far off | 17 ms  | 22 ms  |

Taken on an i5 laptop of 2020: read them as an order of magnitude.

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

## Restyle a part

The tokens, the base styles and the styles of every part are in the cascade layer `nolishido`. A rule of an
app that is in no layer wins over them, whatever its specificity and its order, so a plain class is enough:

```vue
<TextInput v-model="card" label="Card number" class="card-field" />
```

```css
.card-field {
  font-family: var(--font-mono);
}
```

On `TextInput`, `TextArea` and `SelectField` the attributes, `class` included, go to the control. On the
other parts they go to the root. In a `<style scoped>` of Vue, a rule for one of those three controls needs
`:deep(.card-field)`, since the scope of the app does not reach the control.

For the same reason a wide rule in no layer, such as a reset (`* { margin: 0 }` or `button { … }`), also
wins over the parts. Put it in a layer that is named before `nolishido`. This is the first line for an app:

```css
@layer reset, nolishido, app;

@layer reset {
  * {
    margin: 0;
  }
}
```

Put it in a stylesheet that the entry imports first, before anything from `@nolishido/ui`: the order of
the layers is the order in which their names are first seen. The rules of the app then go in `app` or in no
layer. The name `nolishido` is public; the layers inside it are not. The class names of the parts are not
public either.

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
| Select             | `--select-beside-min`                                      |
| Rows of fields     | `--field-row-step`, `--field-row-name-width`               |
| Lists of a text    | `--list-indent`, `--list-mark-size`, `--list-mark-clip`    |
| Foot of a page     | `--page-foot-room`                                         |
| Elevation          | `--elevation-1`, `--elevation-2`                           |
| Lists              | `--layer-list`, `--list-height`                            |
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

## What was tried, and the limits

The parts aim at WCAG 2.2 AA. They use native elements, but for the select, which follows the
[select-only combobox](https://www.w3.org/WAI/ARIA/apg/patterns/combobox/examples/combobox-select-only/) of
the ARIA Authoring Practices, except that leaving it chooses nothing.

- Chrome 159 and Safari 26.5.2: the behaviour that needs a page is tested automatically in both.
- Chrome 159: keys and clicks were walked through, also from 320 to 1440 px wide, with zoom and text at
  200 %, with reduced motion and under a strict content security policy.
- High contrast: only in the emulation of forced colours of Chrome.
- Not tried yet: VoiceOver, real keys in Safari, Windows and typing with an input method. Nor were Firefox
  and macOS 13.3.

Known limits:

- The focus stays on the select while its list is open, and the option pointed at is told by
  `aria-activedescendant`. VoiceOver on macOS 13 and 14 may not say that option
  ([WebKit bug 231724](https://bugs.webkit.org/show_bug.cgi?id=231724)).
- The list of a select is measured against the window. Inside something that scrolls or hides what goes out
  of it, the list can be cut. What covers the top of the window, such as a fixed bar, is not counted.
- Right-to-left layouts are not covered.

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
