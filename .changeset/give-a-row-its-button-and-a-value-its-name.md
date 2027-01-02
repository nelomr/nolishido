---
default: minor
---

# Give a row its button, and a value its name

New in `@nolishido/ui`:

- `FieldRow` takes `labelFor`, which makes the name the label of a field, `labelAfter` for words of the app
  after the name, and a slot `action` for a button at the end of the row.
- The tokens `--field-row-name-width`, `--field-row-value-width`, `--field-row-action-width` and
  `--field-row-step` set the sizes of rows.
- `TextInput` takes `size="short"` for a short value, and keeps the `id` that the app gives.
- `NamedValue` shows a value by its name. A press on the name opens the whole value and a button that copies
  it. In no row or field, what it opens keeps 16 px from the sides of the window.
- `PageFoot` keeps the main button of a long page at the foot of the window, and says that there is more
  below. The token `--page-foot-room`, 7rem, is the room kept over it for what gets the focus.
- Lists of `TextBlock` take the tokens `--list-indent`, `--list-mark-size` and `--list-mark-clip`.

Fields look or work differently, with nothing to change in an app:

- The box of a `TextInput` is 28rem wide at most, with its unit and the button of its help right after it.
- A long unit in a narrow place keeps its words whole.
- A field with no error is 4 px less high.
- A value longer than its box ends with an ellipsis.
- `size` of `TextInput` is now a prop: it no longer reaches the `input`.
- The name of a row that holds a `RadioList` is level with its legend.

So do their helps:

- A help also opens when the pointer rests on its button.
- It opens under its field, or over it with no room under. It opened over its name.
- With `labelledBy`, it opens beside its button when there is room, up to 30rem wide.
- Under its field, when its row, or its place in no row, is under 28rem, it takes the whole width: 432 px in
  a column 27rem wide, where it was 320 px.
- Its sign grows with the text, and its button with it when the sign is larger.

And so do the lists of `TextBlock`:

- Their letters are of 16 px (14), and their words begin 16 px in (20).
- The package draws their dot, in another place than the dot of the browser.
- A row of one line begins 30 px under the one before it (24).
- A list is 12 px under its sentence, as before, and 28 px under a note (12).
- A note is 8 px under its list (12), and begins where the words of the rows begin.
- A sentence is 20 px under a list (12), and 16 px under a note (12).
- Six or more short rows go in two columns when both fit.
- `--text-block-indent` no longer does anything: set `--list-indent`.

`FieldGrid` is deprecated and still works. Use `FieldRow` instead: write a `dl` with one row for each value,
and put its field in the row.
