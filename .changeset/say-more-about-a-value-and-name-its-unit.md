---
default: minor
---

# Say more about a value, and name its unit

A catalog can have `catalog_schema` 3, with two new members:

- `help`, in a kind or an input: a short text about a value, for who asks to read more.
- `units`, in an input with `counts`: the name of the unit of an amount, by what it counts. Nothing is converted.

`nolishido-pack` gives them with `Catalog::help` and `Catalog::unit`, and a plan of `nolishido-engine` has the new
field `PlannedInput::unit`. `@nolishido/pack-sdk` validates catalogs of schema 3. Catalogs of schema 1 and 2 are
read as before, and an earlier version refuses one of schema 3 as `Catalog.UnknownSchema`.
