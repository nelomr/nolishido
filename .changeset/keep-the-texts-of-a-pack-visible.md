---
default: major
---

# Keep the texts of a pack visible

The texts of a pack hold no invisible character, and U+0020 is their only white space: those of the catalog, in
`catalog_schema` 1 and 2, the name of the pack and its legal text, which keeps its line feeds.
`docs/architecture/catalog-format.md` lists the characters. An answer prints those of a received value as `\u`
escapes; a line feed is still a space, and a tab still a tab.

Breaking: `validatePack` refuses a pack with such a character, with `Catalog.Text`, `Member.Name` or
`Member.Disclaimer`.
