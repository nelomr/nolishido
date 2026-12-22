# Frontend

Read when: writing Vue or TS UI code, blocks, state or real-time views.

## Structure

```text
packages/core/<app>/src/  shared app package (name to be fixed when created)
  app/            bootstrap, router, plugin setup (assembly only)
  features/<f>/   core screens only: ask, history, entities, packs, settings
    containers/   components that read state and call the data port; no markup logic beyond layout
    composables/  useX(): Pinia Colada queries/mutations over the data port, Pinia stores
packages/core/ui/src/     @nolishido/ui: presentational blocks + block registry (no Tauri, no stores)
apps/core/desktop/src/    neutral shell: picks the data-port adapter (`invoke`/`Channel` to Rust)
apps/core/web/src/        neutral shell: picks the data-port adapter (wasm engine + `fetch`)
the official app (separate, private repository): reuses the neutral shell and registers its own features and modules
```

The features and containers are shared by the desktop and the Web app. Containers talk to a data
port, never to `invoke` or `fetch` directly; each shell only chooses the adapter behind it.

## Rules

- **Container / presentational**: blocks in `@nolishido/ui` receive typed props and emit events; they never
  call the data port, read stores or hold business rules. Containers connect data to blocks.
- **Atomic design** in `@nolishido/ui`: atoms (value, badge, cell) → molecules (field row, legend) → blocks
  (fields, table, series, depth, gauge, review, receipt).
- **Block registry**: the pack says which block renders a question type; the registry maps block id to
  component. A new block is registered, not added as a branch in a switch.
- **State**: Pinia for UI and session state; Pinia Colada for async data from the data port (`invoke`/HTTP on
  desktop, wasm/`fetch` on web). Real-time streams use `shallowRef` and typed buffers fed by Tauri `Channel`, flushed per animation frame; never
  deep reactivity on telemetry.
- **Charts and tables**: TraceKit for high-frequency series; TanStack Table + vue-virtual for tables;
  heavy libraries load lazily, only when a pack needs them.
- `<script setup lang="ts">`, typed props and emits, no Options API, no `any`.
- Every text comes from the pack or the i18n catalog (English first; another language is added as data);
  no hard-coded copy.
- Accessibility: keyboard navigation and screen-reader text for every block.
- Untrusted text from APIs or packs is rendered as text, never `v-html`. Right-to-left text that comes from data is
  isolated, so it cannot reorder what is around it.

## Visual design

- Light theme only: no dark mode.
- Design tokens are CSS custom properties (colour, typography, spacing, radius, elevation, motion) defined
  in `@nolishido/ui`
  ([`tokens.css`](../../packages/core/ui/src/styles/tokens.css), the normative values); the components are
  built on them.
- `@nolishido/ui` holds the tokens, the base styles, two fonts served from its own files, the atoms and
  molecules of a first screen and the window frame with its sidebar. Its
  [README](../../packages/core/ui/README.md) describes each one.
- No inline styles: the content policy of the apps refuses the `style` attribute. A value computed at run
  time is set as a custom property from a script.
- The pack theme overrides tokens only, never component CSS.
- Originality is required: no generic AI-looking or template look. Contrast meets WCAG 2.2 AA.

## TypeScript conventions

`tsconfig.base.json` is strict (`strict`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`,
`verbatimModuleSyntax`, `erasableSyntaxOnly`); the root `tsconfig.json` extends it. External data (JSON,
IPC, packs, HTTP) enters as `unknown` and is narrowed by type guards, never by `as` casts. Lint rules in
`vite.config.ts` (all `error`):

| Rule                                        | Forbids                                                                   |
| ------------------------------------------- | ------------------------------------------------------------------------- |
| `typescript/no-unsafe-assignment`           | Assigning an `any` value to a variable, property or parameter             |
| `typescript/no-unsafe-member-access`        | Reading a member of an `any` value                                        |
| `typescript/no-unsafe-call`                 | Calling an `any` value                                                    |
| `typescript/no-unsafe-return`               | Returning an `any` value from a function                                  |
| `typescript/no-unsafe-argument`             | Passing an `any` value as an argument                                     |
| `typescript/ban-ts-comment`                 | `@ts-ignore`, `@ts-nocheck` and `@ts-expect-error` without a description  |
| `typescript/no-non-null-assertion`          | The `!` non-null assertion                                                |
| `typescript/no-unsafe-type-assertion`       | `as` casts that narrow a type (unchecked downcasts)                       |
| `typescript/consistent-type-assertions`     | `<T>value` syntax and `{ ... } as T` object literals (`as const` is fine) |
| `typescript/no-unnecessary-type-assertion`  | Assertions that do not change the type                                    |
| `typescript/no-misused-promises`            | Promises where a boolean or a void callback is expected                   |
| `typescript/await-thenable`                 | `await` on a value that is not a thenable                                 |
| `typescript/only-throw-error`               | Throwing anything that is not an `Error`                                  |
| `typescript/switch-exhaustiveness-check`    | A `switch` over a union that misses a member                              |
| `typescript/strict-boolean-expressions`     | Nullable or non-boolean values (objects, `any`) used as conditions        |
| `typescript/prefer-nullish-coalescing`      | `\|\|` or `?:` where `??` is meant                                        |
| `typescript/consistent-type-imports`        | Importing a type-only symbol without `import type`                        |
| `typescript/explicit-module-boundary-types` | Exported functions without explicit parameter and return types            |

Naming conventions (oxlint cannot enforce these):

- camelCase for values and functions; PascalCase for types, interfaces and Vue components.
- kebab-case file names.
- String literal unions instead of `enum` (`erasableSyntaxOnly` rejects `enum` at type-check time).

## Data from Rust

- Types crossing IPC (`invoke` results, `Channel` payloads, events) are generated from the Rust types with
  `ts-rs` (stable); never written by hand. Wasm results use the same generated types and the same `serde`
  configuration as desktop IPC; there are no separate wasm types (no `tsify`). `tauri-specta` is not used while it is a pre-release for Tauri v2.
- `ts-rs` enters with the first command that returns a domain type; `app_info`
  (two strings) does not justify it.
- The frontend does not re-validate at runtime what our own Rust backend returns: Rust validates every
  input, and the generated types are the contract.
- No schema-validation library (Zod, Valibot, ...) is added without a concrete need. Candidates are
  evaluated when it appears: UI form feedback (Rust still validates the command) and pack-sdk
  validation, which uses the same Rust verifier compiled to wasm (pack.md).
- General rule: a dependency enters only when it adds value that the platform (Node 26, web APIs,
  vite-plus, Rust std) does not already give.
