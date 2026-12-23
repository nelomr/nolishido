---
default: minor
---

# Name the values of an answer for people

In a catalog with `catalog_schema` 2, a value of an answer may have a `label`, its name for people. An input that
is not required may have `when_left_out`, which says what is asked when it gets no value. `nolishido-pack` checks
both: a text in every declared language, with a letter or digit, of up to 100 characters for a `label` and 200 for
`when_left_out`. They change no line of an answer and no request. Schema 1 refuses them.
