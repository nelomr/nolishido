# Patterns

Read when: choosing how to structure a feature. Use the pattern named for the problem; do not add a
pattern the problem does not need.

| Problem                                                   | Pattern                                         | Where in Nolishido                                                   |
| --------------------------------------------------------- | ----------------------------------------------- | -------------------------------------------------------------------- |
| Several interchangeable implementations of one capability | **Strategy** (trait / interface)                | Signature algorithms and digests (native and wasm), secret detectors |
| Extend without editing the core                           | **Registry** (plugin registration in the shell) | Plugins and managed state registered in the shell                    |
| Rules that each accept or refuse one thing                | **Specification / Policy**                      | API hosts, required modules, role scoping, review and Ed25519 keys   |
| Behaviour defined by the pack                             | **Interpreter** over declarative data           | Input kinds, answer templates and refusal rules of a catalog         |
| Raw input reaching the domain                             | **Newtype + parse, don't validate**             | Ids, versions, API hosts, the text of a person                       |
| Keep an external format out of the domain                 | **Anti-corruption layer**                       | Pack and API responses mapped to domain types                        |
| UI without business logic                                 | **Container / presentational**                  | Containers and composables of an app + `@nolishido/ui` components    |

## Notes per pattern

- **Newtypes**: parsed at the edge; the domain only sees valid values.
- **Registry**: registration happens only in the shell at startup; modules never register each other.

## Avoid

- A dependency-injection framework (wire by hand in the shell).
- Global event sourcing, CQRS buses or generic repositories without a concrete need.
- Inheritance hierarchies; prefer traits/interfaces and composition.
- Files or modules named `utils`, `helpers`, `shared`, `common`, `manager`.
