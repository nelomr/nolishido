---
default: major
---

# Read catalogs and guard the text of a person

A catalog may say `catalog_schema` 2, where an input of a question type has three reading aids: `marks`,
`only_marked` and `not_beside`. `nolishido-pack` and `@nolishido/pack-sdk` check them; schema 1 is read as
before.

A checked catalog of `nolishido-pack` can be read: its languages, its scopes and its question types with their
inputs. A loaded pack gives its catalog. `value_text`, `takes_numbers` and `value_names` of a catalog say what
an input takes, and `is_hidden_character` says whether a character is invisible.

A load takes the modules built into the app and refuses a pack that requires another one.

`nolishido-pack` is on crates.io for the first time, as is the new crate `nolishido-engine`. The latter
guards a text that a person writes before anything reads it: `InputGuard` refuses one of over 2,000
characters, one that holds a private key, and one with a character that turns the direction of the text;
`AdmittedText` is the text that passed.

Breaking: `verify_pack` refuses a pack that requires modules until `LoadRequest::with_built_in_modules` gives
them.
