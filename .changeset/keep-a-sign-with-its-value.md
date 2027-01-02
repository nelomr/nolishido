---
default: minor
---

# Keep a sign with its value

An app can set three new custom properties: `--text-block-sentence-size`, `--radio-list-title-width` and
`--select-beside-min`.

With nothing changed in an app, this is what it sees in `@nolishido/ui`:

- The words of a table are 4 px nearer to the side.
- The signs next to a number with its unit stay with it.
- A code longer than its line breaks after a `_`, and what follows it begins a line. A code is one
  word with a `_`, of 200 characters at most, that is no number.
- In a table, an app that cuts each `bdi` now cuts a number with its unit too.
- The name of a select that goes over by itself is 4 px nearer to its control.
- A `RadioList` as wide as its content can be wider, and its second lines go beside.
- A title of a `RadioList` that is over its second line takes the whole row.
- The button of a help moves beside the last word when the name takes several lines.

Three cautions about tables:

- A box of the app that cuts at the very edge of a table cuts the ring of the focus of its first name.
- The ring of a region that scrolls needs 4 px more on that side.
- An app that sets `margin: 0` on a table gets its words 4 px in, and one that sets `width: 100%` gets the
  table 4 px short at its end.
