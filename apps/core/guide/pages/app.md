# Build an app

This page takes you from a new Tauri app to your own tray app, with a window drawn with the components.

You need what [Get started](/start) lists, with Rust 1.100 or later. You do not need a copy of the repository.

## Create the app

```sh
pnpm create tauri-app
```

Choose a name and an identifier of your own, then `TypeScript / JavaScript`, `pnpm`, `Vue` and `TypeScript`. The list of templates begins on `Vanilla`, so move to `Vue`. The identifier must not begin with `com.nolishido`, and the app must not use the name Nolishido or its logos ([trademark rules](https://github.com/nelomr/nolishido/blob/main/TRADEMARK.md)).

The commands below take `my-app` as the name.

## Add the packages

The starter comes with a plugin that opens links, which this app does not use.

```sh
cd my-app
pnpm install
pnpm add @nolishido/ui
pnpm remove @tauri-apps/plugin-opener
cd src-tauri
cargo add nolishido-shell
cargo add tauri@2 --features tray-icon,image-png
cargo add tauri-build@2 --build
cargo remove tauri-plugin-opener
```

## Declare and grant the commands

The shell has two commands. Your app has to declare them, and say which window may call them.

Replace `src-tauri/build.rs` with this:

<<< ../../desktop/src-tauri/build.rs#commands

Delete `src-tauri/capabilities/default.json` and create `src-tauri/capabilities/main.json`:

<<< ../../desktop/src-tauri/capabilities/main.json

## Configure the app

Replace `src-tauri/tauri.conf.json` with this file, and change `My App` and `com.example.my-app` to your name and identifier.

<<< ../examples/app/tauri.conf.json

The window has to be labelled `main`. `visible` is `false` because the shell shows the window itself, once it has put it back where you left it. The `csp` line lets your page load only its own files, so a script from elsewhere does not run, and `devCsp` also lets the development server in. The shell sets no policy of its own.

## Make the icons

Make the icons of the app from a square PNG of your own. Run this in `my-app`:

```sh
pnpm tauri icon path/to/your-icon.png
```

The shell needs a tray icon for each of its six states, in two sets. The tray starts at rest, and only your app changes it, with [`set_tray_state`](https://github.com/nelomr/nolishido/blob/main/crates/core/shell/README.md#extending). To start, copy your small icon to all twelve; if it is an opaque square, macOS shows a plain filled square in the tray, since it reads only the shape. This runs on macOS, Linux and Git Bash:

```sh
cd src-tauri/icons
mkdir -p tray/contrast
for state in idle thinking success warning error awaiting-signature; do
  cp 32x32.png "tray/$state.png"
  cp 32x32.png "tray/contrast/$state.png"
done
```

Draw your own later. macOS uses the files in `tray/`, so make them black on a transparent background. Windows and Linux use the files in `tray/contrast/`.

## Start the shell

Create `src-tauri/src/tray_icons.rs`:

<<< ../../desktop/src-tauri/src/tray_icons.rs#icons

Replace `src-tauri/src/lib.rs` with this:

<<< ../../desktop/src-tauri/src/lib.rs#app

Replace `src-tauri/src/main.rs` with this. Change `nolishido_shell_desktop_lib` to the `name` under `[lib]` in your `src-tauri/Cargo.toml`, which is `my_app_lib` here.

<<< ../../desktop/src-tauri/src/main.rs#main

## Draw the window

Delete `src/App.vue`. Create `src/app-window.vue`, and change `My App` to your name:

<<< ../examples/app/app-window.vue#app

Replace `src/main.ts` with this:

<<< ../examples/app/main.ts#app

## Run it

In `my-app`:

```sh
pnpm tauri dev
```

The first build takes several minutes.

Your window opens and shows the name, the identifier and the version that the shell answers. The tray has an icon, with a menu to show the app or quit it. Closing the window leaves the app in the tray.

`pnpm tauri build` makes the installer. Tauri explains how to [distribute it](https://v2.tauri.app/distribute/) and how to sign it for [macOS](https://v2.tauri.app/distribute/sign/macos/) and [Windows](https://v2.tauri.app/distribute/sign/windows/). For updates, read the README of [`nolishido-updater`](https://github.com/nelomr/nolishido/blob/main/crates/core/updater/README.md).

Next, see [what else the components do](/components) and [what your app has to do to stay safe](/security). To add your own plugins and state, read [Extending](https://github.com/nelomr/nolishido/blob/main/crates/core/shell/README.md#extending) in the README of the shell.

## Add a command of your own

The shell keeps the command handler of the app for its own two commands, so yours go in a small Tauri plugin inside your app. This one counts the words of a text.

Create `src-tauri/src/words.rs`. The page is not trusted, so the command refuses a text that is too long:

<<< ../../../../crates/core/shell/tests/fixtures/extension-app/src/words.rs#words

Replace `src-tauri/src/lib.rs` with this, which gives the plugin to the shell:

<<< ../../../../crates/core/shell/tests/fixtures/extension-app/src/lib.rs#app

Replace `src-tauri/build.rs` with this, which declares the command under the name of its plugin:

<<< ../../../../crates/core/shell/tests/fixtures/extension-app/build.rs#commands

Create `src-tauri/capabilities/words.json`, which grants the command to the window:

<<< ../../../../crates/core/shell/tests/fixtures/extension-app/capabilities/words.json

A window without this grant is refused, and the command does not run.

Create `src/word-count.vue`, which calls the command by the name of the plugin and its own:

<<< ../examples/app/word-count.vue#app

In `src/app-window.vue`, import it with `import WordCount from "./word-count.vue";` and put `<WordCount />` just before `</AppFrame>`. Stop the app and run it again. Write a text in the window and press "Count words".
