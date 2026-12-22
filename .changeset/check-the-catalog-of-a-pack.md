---
default: major
---

# Check the catalog of a pack

`validatePack` of `@nolishido/pack-sdk` is stricter: it now checks the `catalog` of a pack manifest with the
rules of `catalog_schema` 1, and refuses a pack whose catalog breaks one with a `Catalog.` code and the
place of the fault (`at`). A pack with an empty catalog, accepted before, is refused. A few refusals for what a
catalog holds (128 levels of nesting, a number such as `1e400`, a text that cannot be decoded) move from
`Malformed.Shape` to a `Catalog.` code.
