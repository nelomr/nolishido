# Frontend

Read when: writing Vue or TS UI code or state.

## Structure

```text
apps/core/desktop/src/    neutral shell: the frontend of the desktop app
  app/            assembly only: mounts the app, sets up its plugins, holds the texts of the shell
  features/about/ the one screen: ports/, adapters/ (`invoke`), composables/, containers/, components/
packages/core/ui/src/     @nolishido/ui: presentational components and styles (no Tauri, no stores)
the closed-source official Nolishido app builds on this core
```

A container talks to a port, never to `invoke` or `fetch` directly; an adapter implements the port, and
`app/` provides it.

## Rules

- **Container / presentational**: the components of `@nolishido/ui` and of a feature receive typed props and
  emit events; they never call a port, read stores or hold business rules. Containers connect data to them.
- **Atomic design** in `@nolishido/ui`: atoms (button, icon, text input) → molecules (field row, screen
  header), and the frame of a window with its sidebar.
- **State**: Pinia for UI and session state; Pinia Colada for async data from a port.
- `<script setup lang="ts">`, typed props and emits, no Options API, no `any`.
- A component holds no literal copy: the neutral shell keeps its English texts in `app/shell-texts.ts`, and
  `@nolishido/ui` takes its texts as props.
- Accessibility: keyboard navigation and screen-reader text for every component.
- Untrusted text is rendered as text, never `v-html`. Right-to-left text that comes from data is isolated, so
  it cannot reorder what is around it.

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

- The one command of the neutral shell is `app_info`. The port of its feature declares the type of the result
  by hand, and the adapter narrows the result from `unknown` with a type guard.
- Rust validates every input of a command: the frontend is not trusted.
- No schema-validation library (Zod, Valibot, ...) is added without a concrete need.
- General rule: a dependency enters only when it adds value that the platform (Node 26, web APIs,
  vite-plus, Rust std) does not already give.
