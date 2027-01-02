---
title: Nolishido Core developer guide
titleTemplate: false
---

# What Nolishido Core is

Nolishido Core is a set of Rust crates and npm packages for desktop apps that live in the system tray, made with Tauri v2 and Vue. It gives an app its tray and window behaviour, and components to draw its screens. It can also ask an API a question that a signed pack describes, with a plan that your app shows the person before anything is sent.

With plain Tauri you put together yourself what every tray app needs, such as tray states, a single running copy and a window that comes back where you left it. The README says [what the core solves](https://github.com/nelomr/nolishido/blob/main/README.md#what-it-solves).

## Which to take

For a tray app, take `nolishido-shell` and follow [Build an app](/app).

For the screens, take `@nolishido/ui` and read [Use the components](/components).

A pack is a signed file that says which questions can be put to an API, and how. Its publisher signs it, and an app installs it only if a signed registry lists it. A plan is what the person reads before a question is sent: each value as typed and as sent, and the address. A plain tray app needs none of this.

For a question to an API through a signed pack, three crates take part, in this order:

1. `nolishido-pack` verifies a pack and reads the questions in it. Start at [Read a loaded pack](https://github.com/nelomr/nolishido/blob/main/crates/core/pack/README.md#read-a-loaded-pack).
2. `nolishido-engine` makes the plan of a question, which the person sees. Read [From a question to a receipt](https://github.com/nelomr/nolishido/blob/main/crates/core/engine/README.md#from-a-question-to-a-receipt).
3. `nolishido-plan-executor` sends the request of the plan and ends its run. Read [One plan, one run](https://github.com/nelomr/nolishido/blob/main/crates/core/plan-executor/README.md#one-plan-one-run).

These crates also take types of `nolishido-trust`, such as the keys and the clock, so add it in the same version.

The tests of `nolishido-pack` have a [complete sample pack](https://github.com/nelomr/nolishido/blob/main/crates/core/pack/tests/golden/sample_pack.json). It is the content of a pack, before it is signed.

## Packages

Each crate and npm package has a README of its own, in [the repository](https://github.com/nelomr/nolishido).

<!-- @include: ../../../../README.md#packages -->

## Before you depend on it

- Versions are 0.x. The public API can change in a minor release, as the [version policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) says. The [changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md) begins with the present version.
- Tauri builds for macOS, Windows and Linux. The configuration of the app asks for macOS 13.3 or later. The checks of each change run on Linux, and the Windows build and the keychain tests are run by hand.
- The code is under the [MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE). The fonts and icons keep their own [licences](/licences).
- An app built on the core can be closed source and sold. The files of the core stay under the MPL-2.0, also the ones that you change, and you have to tell whoever gets your app how to get their source. You can [copy the code that these pages show](/licences#the-samples) with no condition.
- Nobody independent has audited the code.
- This core is the public part of [Nolishido](https://nolishido.com). The official app is built on it and is closed source.
- Pull requests are not accepted. Issues are turned off, so there is no support channel. [Forks are welcome](https://github.com/nelomr/nolishido/blob/main/CONTRIBUTING.md) under their own name: the [trademark rules](https://github.com/nelomr/nolishido/blob/main/TRADEMARK.md) do not let them use the name Nolishido or its logos.
