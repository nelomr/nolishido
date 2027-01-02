# What Nolishido Core is

Nolishido Core is a set of Rust crates and npm packages for desktop apps that live in the system tray, made with Tauri v2 and Vue. It gives an app its tray and window behaviour, and components to draw its screens. It can also ask an API a question that a signed pack describes, with a plan that your app shows the person before anything is sent.

## Which to take

For a tray app, take `nolishido-shell` and follow [Build an app](/app).

For the screens, take `@nolishido/ui` and read [Use the components](/components).

For a question to an API through a signed pack, three crates take part, in this order:

1. `nolishido-pack` verifies a pack and reads the questions in it. Start at [Read a loaded pack](https://github.com/nelomr/nolishido/blob/main/crates/core/pack/README.md#read-a-loaded-pack).
2. `nolishido-engine` makes the plan of a question, which the person sees. Read [From a question to a receipt](https://github.com/nelomr/nolishido/blob/main/crates/core/engine/README.md#from-a-question-to-a-receipt).
3. `nolishido-plan-executor` sends the request of the plan and ends its run. Read [One plan, one run](https://github.com/nelomr/nolishido/blob/main/crates/core/plan-executor/README.md#one-plan-one-run).

The tests of `nolishido-pack` have a [complete sample pack](https://github.com/nelomr/nolishido/blob/main/crates/core/pack/tests/golden/sample_pack.json). It is the content of a pack, before it is signed.

## Packages

Each crate and npm package has a README of its own, in [the repository](https://github.com/nelomr/nolishido).

<!-- @include: ../../../../README.md#packages -->

## Before you depend on it

- Versions are 0.x. The public API can change in a minor release, as the [version policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) says.
- The code is under the [MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE). The fonts and icons keep their own [licences](/licences).
- Nobody independent has audited the code.
- The official Nolishido app is built on this core and is closed source.
- Pull requests are not accepted and issues are turned off. [Forks are welcome](https://github.com/nelomr/nolishido/blob/main/CONTRIBUTING.md) under their own name: the [trademark rules](https://github.com/nelomr/nolishido/blob/main/TRADEMARK.md) do not let them use the name Nolishido or its logos.
