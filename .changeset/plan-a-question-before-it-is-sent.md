---
default: minor
---

# Plan a question before anything is sent

`nolishido-engine` makes the plan of a question: what a person sees before its request is sent.

- `Engine` is built with an `InputGuard` and the `ValueCheck`s of a build, and `modules` gives the ids of both, for the
  load of a pack.
- `Engine::plan` takes a loaded pack and a `PlanRequest`. It judges every value: with the guard, for characters that
  are not seen, by the rules of the catalog, for amounts with nothing to count, and with the checks whose module the
  pack requires. A `PlanRefusal` has a code and the name of the input, and holds nothing of a value.
- A `Plan` shows the pack, the question type, each value as given and as sent, what was left out, the full address and
  the cost. It gives one `PlannedRequest`, and neither can be copied.

It sends nothing. The crate exports the types of `nolishido-trust` that a plan shows.
