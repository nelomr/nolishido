---
default: minor
---

# Give a row its button, and a value its name

New in `@nolishido/ui`:

- `FieldRow` takes `labelFor`, which makes the name the label of a field, `labelAfter` for words of the app
  after the name, and a slot `action` for a button at the end of the row. Four tokens set the sizes:
  `--field-row-name-width`, `--field-row-value-width`, `--field-row-action-width` and `--field-row-step`.
- `TextInput` takes `size="short"` for a short value, and keeps the `id` that the app gives.
- `NamedValue` shows a value by its name. A press on the name opens the whole value and a button that copies
  it.
- `PageFoot` keeps the main button of a long page at the foot of the window, and says that there is more
  below.
- Lists of `TextBlock` take the tokens `--list-indent`, `--list-mark-size` and `--list-mark-clip`.

Some parts look different, with nothing to change in an app:

- The field of a `TextInput` is 28rem wide at most. Its unit and the button of its help are beside it.
  A long unit in a narrow place keeps its words whole.
- A help also opens when the pointer rests on its button. It opens under its field, or over it when there
  is no room under. With `labelledBy`, it opens beside the button when there is room. Over its field it is
  as wide as its words.
- A help in no field or row keeps 16 px from the sides of the window.
- The sign of a help grows with the text, and its button with it when the sign is larger.
- A value longer than its field ends with an ellipsis.
- A list of `TextBlock` has letters of 16 px and a dot of its own, lighter and in another place than the dot
  of the browser.
- Six or more short rows of a list go in two columns when both fit.
- A note under a list begins where the words of its rows begin.
- `--list-indent` takes the place of `--text-block-indent`, which no longer does anything.

`FieldGrid` is deprecated and still works. Use `FieldRow` instead: write a `dl` with one row for each value,
and put its field in the row.
