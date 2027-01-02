# Frontend

Read when: writing Vue or TS UI code or state.

## Structure

```text
apps/core/desktop/src/    neutral shell: the frontend of the desktop app
  app/            assembly only: mounts the app, sets up its plugins, holds the texts of the shell
  error-report/   unexpected errors, from their sources to the shell: ports/, adapters/ (`invoke`)
  features/about/ the one screen: ports/, adapters/ (`invoke`), composables/, containers/,
                  components/ (with about-texts.ts)
packages/core/ui/src/     @nolishido/ui: presentational components and styles (no Tauri, no stores)
  blocks/         the blocks that draw data: text, fields, table
apps/core/guide/          developer guide of the core, a VitePress site that draws @nolishido/ui
  pages/          the pages, in Markdown
  examples/       the samples that the pages show, and draw
  page-check/     what stops its build, as pure functions
  tests/          of those functions, and of the built pages in a browser
the closed-source official Nolishido app builds on this core
```

A container talks to a port, never to `invoke` or `fetch` directly; an adapter implements the port, and
`app/` provides it.

## Rules

- **Container / presentational**: the components of `@nolishido/ui` and of a feature receive typed props and
  emit events; they never call a port, read stores or hold business rules. Containers connect data to them.
- **Atomic design** in `@nolishido/ui`: atoms (button, icon, text input, text area, status badge) →
  molecules (field row, screen header, select, radio list, notice, load notice), and the frame of a window
  with its sidebar. Over the molecules, in `blocks/`, are the blocks that draw data.
- **Blocks**: `TextBlock`, `FieldsBlock` and `TableBlock` are presentational like the rest. They draw values as
  they came, and the app chooses the block and orders, pages and formats the data. A block that orders or
  pages asks by an event and draws what it is given. No type of a library that they use is public. Their
  contract is in the [README](../../packages/core/ui/README.md#blocks).
- **State**: Pinia for UI and session state; Pinia Colada for async data from a port.
- `<script setup lang="ts">`, typed props and emits, no Options API, no `any`.
- A component holds no literal copy: it takes its texts as props. A feature declares the type of its texts,
  with the English ones beside it, and `app/` gives them. A sentence with a value in it is a function.
- The visible texts of a crate stay together in one file for each surface, in English. When the UI has
  languages, the crate takes them from the app that registers it, with the English ones as default.
- **Loads**: a screen shows its data, or a
  [`LoadNotice`](../../packages/core/ui/README.md#loadnotice) that says that it loads or that it failed, with a
  button to try again. Each query states its `staleTime`; a failed one is asked again when a hidden window is
  shown, whatever it states. If a refresh fails, the data stays with the notice above it, saying
  "`<What>` could not be updated.". An empty result is a success, and the component of the data says so.
- **Errors**: what no code handles goes to the log through `error-report/`, without its message: its kind, from
  a closed list ([`error-kinds.ts`](../../apps/core/desktop/src/error-report/error-kinds.ts), where the name of
  a class of our own is added), its source and its place, each different one once in a run. So does a load that
  fails by an error of our own code, not one that a command refuses. A watcher is made inside a component:
  outside one, its error reaches nobody in production. A command that fails writes its cause in Rust. Two are
  not seen: one at the top of a module, before the app starts, and one of a Pinia Colada mutation, so a screen
  that writes shows and reports its own. The place is known only in a built app.
- **Layers**: [`vite.config.ts`](../../vite.config.ts) refuses an import that skips a layer. A file of a
  feature lives in the folder of its layer (a store in `stores/`), with no folders inside, and imports nothing
  of another feature or of `app/`.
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
  molecules of screens and forms, the blocks that draw data, and the window frame with its sidebar. Its
  [README](../../packages/core/ui/README.md) describes each one.
- **Cascade layers**: `nolishido.tokens`, `nolishido.base` and `nolishido.components`, from the weakest to
  the strongest. `tokens.css`, `base.css` and each `<style scoped>` begin with that order, so it does not
  depend on which is loaded first, and hold all their rules in their layer. A rule of an app in no layer wins
  over them.
- No inline styles: the content policy of the apps refuses the `style` attribute. A value computed at run
  time is set as a custom property from a script.
- Originality is required: no generic AI-looking or template look. Contrast meets WCAG 2.2 AA.
- A template has no logic beyond a short condition, a list or a call. The rest is a computed value or a
  function in a `.ts`. What repeats in a `v-for` and has elements and events of its own is a component. The list
  of the sidebar is older than this rule: it is split when it next changes.
- CSS is flat: one class for each part (`block__part`, `block--variant`), no nested rules, and a block styles
  only its own parts.
- Sizes, colours and times come from tokens; a measure that only one component uses is a custom property at
  its root.

## The page of every part and the tests in a browser

- `pnpm --filter @nolishido/ui dev` serves every part in every state
  ([`dev/`](../../packages/core/ui/dev)). The states are those of
  [`tests/component-examples.ts`](../../packages/core/ui/tests/component-examples.ts), so a new one is on the
  page too. The states of the frame take the whole window, at `#AppFrame`. The page is not in the npm package.
- The tests that need a page, with its cascade, layout and focus, are `tests/*.browser.ts`. `vp test` does
  not take them. `pnpm --filter @nolishido/ui test:page` runs them all in a Chrome with no window, as CI
  does ([Testing](../testing.md#tests-in-a-page)).
- Where the outcome depends on what the browser does with a key or a press, such as where Tab goes, the test
  is a `*.input.browser.ts` and sends it with the commands of
  [`tests/real-input.ts`](../../packages/core/ui/tests/real-input.ts): the events of `userEvent` are made in
  the page, so they reach what Tab would not.

## Logic in `.ts`

- A `.vue` file holds props and calls; its logic is in `.ts`. `vp check` does not type the `.vue` files. Those
  of `@nolishido/ui` are typed by `vue-tsc` in the build of its declarations, which a test of `vp test` runs.
  A test that draws a component fails on a warning of Vue, as for a missing or wrong prop.
- A composable holds listeners and state; what it decides is a plain function beside it, which a test calls.

## TypeScript conventions

`tsconfig.base.json` is strict (`strict`, `noUncheckedIndexedAccess`, `exactOptionalPropertyTypes`,
`verbatimModuleSyntax`, `erasableSyntaxOnly`); the root `tsconfig.json` extends it. External data (JSON,
packs, HTTP) enters as `unknown` and is narrowed by type guards, never by `as` casts. The results of our own
commands are under [Data from Rust](#data-from-rust). Lint rules in `vite.config.ts` (all `error`):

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

- The shape of a result of our own command is trusted: the adapter is `invoke<AppInfo>("app_info")`, with no
  type guard. A type written by hand is held by a test in Rust that reads the names of the answer.
- The content is not. Hostile data (network, packs, files) enters in Rust, which parses it into types before it
  answers. A string in a result is drawn as text, never as HTML, an address, a style, a selector or the name of
  a command. What the page itself reads (JSON, a message of another window, `fetch`) enters as `unknown`.
- A command that can fail for more than one reason answers an error with a `kind`; the screen chooses a text by
  it and never shows the text of Rust. Large amounts, and a `u64` that can pass 2^53, are decimal strings.
- Rust validates every input of a command: the frontend is not trusted.
- No schema-validation library (Zod, Valibot, ...) is added without a concrete need.
- General rule: a dependency enters only when it adds value that the platform (Node 26, web APIs,
  vite-plus, Rust std) does not already give.
