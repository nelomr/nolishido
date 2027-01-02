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

Replace `src-tauri/tauri.conf.json` with this file, and change `productName`, `identifier` and the window `title` to yours.

<<< ../../desktop/src-tauri/tauri.conf.json

The window has to be labelled `main`. The two `csp` lines say what the page may load: the shell sets no policy, so this one is yours to keep.

## Make the icons

Make the icons of the app from a square PNG of your own. Run this in `my-app`:

```sh
pnpm tauri icon path/to/your-icon.png
```

The tray needs one icon for each of its six states, in two sets. To start, copy your small icon to all twelve; if it is an opaque square, macOS shows a plain filled square in the tray, since it reads only the shape. This runs on macOS, Linux and Git Bash:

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

<<< ../../desktop/src-tauri/src/main.rs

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

Next, see [what else the components do](/components) and [what your app has to do to stay safe](/security). To add your own plugins and state, read [Extending](https://github.com/nelomr/nolishido/blob/main/crates/core/shell/README.md#extending) in the README of the shell.
