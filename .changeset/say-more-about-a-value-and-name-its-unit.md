---
default: minor
---

# Say more about a value, and name its unit

A catalog can have `catalog_schema` 3, with two new members:

- `help`, in a kind or an input: a short text about a value, for who asks to read more.
- `units`, in an input with `counts`: the name of the unit of an amount, by what it counts. Nothing is converted.
  The name begins with a letter and does not end with a space, since it is read beside a number.

`nolishido-pack` gives them with `Catalog::help` and `Catalog::unit`, and a plan of `nolishido-engine` has the new
field `PlannedInput::unit`. An app that shows an amount of a plan has to show its unit beside it:

```rust
match &input.unit {
    Some(unit) => println!("{}: {} {unit}", input.description, input.given),
    None => println!("{}: {}", input.description, input.given),
}
```

`Catalog::takes_a_choice` says whether the kind of an input is a `choice`, in a catalog of any schema.

Update `nolishido-pack` and `nolishido-engine` together. `nolishido-engine` 0.6.3 accepts this version of
`nolishido-pack`, but its plans drop the unit and say nothing.

`@nolishido/pack-sdk` validates catalogs of schema 3. Catalogs of schema 1 and 2 are read as before, and an
earlier version refuses one of schema 3 as `Catalog.UnknownSchema`.
