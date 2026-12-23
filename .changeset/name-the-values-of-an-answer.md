---
default: minor
---

# Say in a catalog what its values are and how its inputs are read

A catalog with `catalog_schema` 2 has four more optional members, which `nolishido-pack` and
`@nolishido/pack-sdk` check. Schema 1 refuses them, and none changes a request or a line of an answer.

- `label`, in a value of an answer: its name for people, of up to 100 characters with a letter.
- `when_left_out`, in an input that is not required: what is asked when it gets no value, of up to 200 characters
  with a letter.
- `counts`, in an input that takes one number: the input before it whose value it is an amount of. A required input
  counts only a required one.
- `by_order`, in a question type: the inputs whose values can be told apart by their order alone, named in the order
  of the inputs. None of them needs a mark, has `counts` or takes a list.

`TypeInput::when_left_out`, `TypeInput::counts` and `QuestionType::by_order` read them from a checked catalog.
