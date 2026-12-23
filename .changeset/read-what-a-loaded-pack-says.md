---
default: minor
---

# Read what a loaded pack says

`nolishido-pack` gives what an app shows of a pack and of a checked catalog.

- `VerifiedPack`: `name`, `legal_text` and `required_modules`.
- `Catalog`: `language`, `topics`, `profiles`, `hint`, `example` and `name_of`.
- The new `Topic`, `Profile` and `Mode`; `title` in `Scope` and `QuestionType`; `examples`, `topic`, `profiles` and
  `routes` in `QuestionType`; `description` and `is_sent` in `TypeInput`.

A text is read in a language that the catalog declares, spelled as it spells it. `PackId` and `ModuleId` of
`nolishido-trust` give their text with `as_str`.
