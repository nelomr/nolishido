# Patterns

Read when: choosing how to structure a feature. Use the pattern named for the problem; do not add a
pattern the problem does not need.

| Problem                                                   | Pattern                                         | Where in Nolishido                                                                     |
| --------------------------------------------------------- | ----------------------------------------------- | -------------------------------------------------------------------------------------- |
| Answer a question in fixed, replaceable steps             | **Pipeline** (chain of stages)                  | Engine: rules → classifier → options → plan → budget policy → run → template → receipt |
| Several interchangeable implementations of one capability | **Strategy** (trait / interface)                | Rails, signers, LLM classifiers, store backends                                        |
| Extend without editing the core                           | **Registry** (plugin registration in the shell) | Modules, blocks, entity kinds, rails                                                   |
| Composable spending and safety rules                      | **Specification / Policy**                      | Per-call cap, session and daily budget, permission window, kill switch                 |
| Behaviour defined by the pack                             | **Interpreter** over declarative data           | Rules, templates, block mapping, entity validators                                     |
| A transaction must never skip review or signature         | **Typestate**                                   | `Prepared → Reviewed → Signed → Submitted`                                             |
| Raw input reaching the domain                             | **Newtype + parse, don't validate**             | Amounts, addresses, ids, URLs, question text                                           |
| Immutable audit trail                                     | **Append-only log** (event sourcing, light)     | Receipts, payments, credential events. Not the whole app.                              |
| Decouple producers and consumers of events                | **Observer / event bus**                        | Tray state, monitors, live debugger                                                    |
| Keep an external format out of the domain                 | **Anti-corruption layer**                       | Pack and API responses mapped to domain types                                          |
| UI without business logic                                 | **Container / presentational**                  | Composables (containers) + `@nolishido/ui` blocks                                      |

## Notes per pattern

- **Pipeline**: each stage is a pure function or a port call with typed input/output; stages do not
  reach into each other. A new stage is a new step in the list, not a branch inside another stage.
- **Policy**: each policy answers `allow | refuse(reason)` for a proposed payment; the budget composes
  them with AND. One policy per file, each mutation-tested.
- **Typestate**: only `Signed` has `submit()`; only `Reviewed` can be signed; review requires the user
  action. The compiler enforces "the user signs".
- **Newtypes**: amounts are decimal newtypes (never floats), parsed at the edge; the domain only sees
  valid values.
- **Append-only log**: rows are inserted, never updated or deleted; corrections are new rows.
- **Registry**: registration happens only in the shell at startup; modules never register each other.

## Avoid

- A dependency-injection framework (wire by hand in the shell).
- Global event sourcing, CQRS buses or generic repositories without a concrete need.
- Inheritance hierarchies; prefer traits/interfaces and composition.
- Files or modules named `utils`, `helpers`, `shared`, `common`, `manager`.
