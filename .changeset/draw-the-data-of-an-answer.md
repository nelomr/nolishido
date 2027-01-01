---
default: minor
---

# Draw the data of an answer

`@nolishido/ui` has three blocks that draw data as it came: `TextBlock` for sentences, lists and notes with
their values, `FieldsBlock` for values beside their names and `TableBlock` for rows and columns. A table of
more than 200 rows scrolls inside itself, draws what is in sight and asks the app for the rows that it lacks,
by pages of 100; it asks for an order and the app makes it. `AppNotice`
has a default slot, drawn after its words, for a block of data. `IconName` has `chevron-up` and `chevrons-up-down`.

The package now depends on `@tanstack/vue-table` and `@tanstack/vue-virtual`. No type of theirs is part of its
API, and there is nothing to change in an app.
