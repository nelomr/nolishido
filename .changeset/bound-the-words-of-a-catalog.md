---
default: major
---

# Bound the words of a catalog and settle the API of the pack crate

The keywords, the words of the reading aids and the alias names of a catalog have up to 1,048,576 characters in
all. A keyword, an example question and a word of a reading aid have at least one letter. An alias name that is a
value of its kind in another case must stand for that value. A pattern has at most 32 groups one inside another,
and no repetition right after another one. A code such as `\xE9` names only a character outside ASCII. A request is
a `GET` with no body.

A loaded pack gives its API host with `api_host`, and `ApiHost` of `nolishido-trust` gives its text with `as_str`.
The wasm exports of `nolishido-pack` need the feature `wasm-exports`.

Breaking: `validatePack`, `previewAnswer` and `previewRequest` refuse a pack or a catalog that does not follow
these rules, in `catalog_schema` 1 and 2.
