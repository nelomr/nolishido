---
default: major
---

# Add the controls of a form

`@nolishido/ui` has `TextArea`, `SelectField`, `RadioList`, `FieldGrid`, `AppNotice` and `StatusBadge`, with
the types `SelectOption`, `RadioOption`, `RadioGroup` and `NoticeTone`, and the icon `check`. `TextInput`
also takes `labelLang`, `labelledBy`, `unit`, `hintLang`, `hintLead` and `hintAfter`, and its `label` is
optional. `FieldRow` has `labelLang` and a slot for the value, and its `value` is optional. `ScreenHeader`
has `note` and an `aside` slot. `AppNotice` has a slot `text` and `TextInput` a slot `error`, to draw that
sentence with parts of its own, such as a name in another language. `FieldGrid` lays fields side by side,
with their boxes in line also under names of different lengths. `AppButton`, `TextInput` and `ScreenHeader`
expose `focus()`, and `TextInput` and `TextArea` expose `select()`.

Four things change for an app of today.

**The styles are in the cascade layer `nolishido`, so a rule of an app in no layer wins over the parts.** A
class of yours now restyles a part whatever its specificity. A wide rule, such as a reset, now wins too.

Before, the margin and the look of the parts won over this:

```css
* {
  margin: 0;
}
```

After, put it in a layer that is named before `nolishido`, in a stylesheet that is imported before anything
from `@nolishido/ui`:

```css
@layer reset, nolishido, app;

@layer reset {
  * {
    margin: 0;
  }
}
```

**A `FieldRow` takes its width from its place, and stacks under 28rem.** It no longer gives its width to a
`dl` that is sized by its content, and in a narrow row the value goes under the label.

Before, the `dl` was as wide as its rows:

```css
.details {
  display: inline-block;
}
```

After, give the `dl` a width of its own:

```css
.details {
  display: inline-block;
  width: 100%;
}
```

**An `AppButton` is as wide as its label.** It no longer fills a grid cell or a flex column by itself.

Before, the button was as wide as the column:

```vue
<div class="actions">
  <AppButton label="Renew" />
</div>
```

```css
.actions {
  display: flex;
  flex-direction: column;
}
```

After, give the button a class and that width:

```vue
<div class="actions">
  <AppButton label="Renew" class="wide-button" />
</div>
```

```css
.wide-button {
  width: 100%;
}
```

**An attribute given to `ScreenHeader` goes to its root, not to the `h1`.** This includes `class`, `id` and
`aria-*`.

Before, the `h1` had the class and the `id`:

```vue
<ScreenHeader title="Loans" class="page-title" id="loans-title" />
```

After, the element around the `h1` has them. To style the title, select the `h1` inside, in a style that is
not scoped:

```css
.page-title h1 {
  font-family: var(--font-mono);
}
```

To move the focus to the title, call `focus()` of the component. An `id` that named a region by the title
now names it by the note and the `aside` too: give the region its name with `aria-label`.
