# Get started

This page runs the app of the repository on your computer.

You need Git, Node.js 26.15.1 or later, pnpm 12, Rust installed with [rustup](https://rustup.rs), and what [Tauri asks of your system](https://v2.tauri.app/start/prerequisites/). rustup takes the Rust version that the repository names, and pnpm its own.

```sh
git clone https://github.com/nelomr/nolishido.git
cd nolishido
pnpm install
pnpm --filter @nolishido/shell-desktop tauri dev
```

This copies the repository, installs its packages and starts the app. The first build takes several minutes. `pnpm install` ends with a note that some packages await approval, and you do not need to approve any.

## What you see

A window opens with a sidebar and an About screen, which shows the name and the version of the app. The app also has an icon in the tray, with a menu to show it or quit it. Closing the window hides it and the app keeps running.

## Where the code is

- [`apps/core/desktop/src`](https://github.com/nelomr/nolishido/tree/main/apps/core/desktop/src) is the page, in Vue.
- [`apps/core/desktop/src-tauri`](https://github.com/nelomr/nolishido/tree/main/apps/core/desktop/src-tauri) is the Tauri app.
- [`crates/core/shell`](https://github.com/nelomr/nolishido/tree/main/crates/core/shell) is the library that gives it the tray and the window.

To make an app of your own, go to [Build an app](/app).
