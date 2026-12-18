# nolishido-shell

[![crates.io](https://img.shields.io/crates/v/nolishido-shell?style=flat-square)](https://crates.io/crates/nolishido-shell)
[![docs.rs](https://img.shields.io/docsrs/nolishido-shell?style=flat-square)](https://docs.rs/nolishido-shell)
[![Licence](https://img.shields.io/crates/l/nolishido-shell?style=flat-square)](https://github.com/nelomr/nolishido/blob/main/LICENSE)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)

A Rust library that gives a Tauri v2 tray app its groundwork: a tray with states, single instance,
window state, close to tray, logging and a one-command IPC surface. The app supplies only its Tauri
context, its tray icons and its own plugins and state.

## Features

- **Tray with states.** The tray shows what the app is doing without opening a window: six states (`idle`,
  `thinking`, `success`, `warning`, `error`, `awaiting_signature`), each with its own icon and the tooltip
  `"<product name> - <label>"`. macOS uses the template icon set, Windows and Linux the contrast set.
- **Single instance.** A second launch focuses the running `main` window instead of starting another process.
- **Window state.** The `main` window geometry is saved and restored, and checked against the connected displays.
- **Close to tray.** Closing `main` hides it and the app keeps running; the tray menu has Show and Quit.
- **Deny-by-default IPC.** The shell registers one command, `app_info`, which returns `version`,
  `identifier` and `productName`. The app declares it and grants it per window.
- **Logging.** Logs go to the app log directory only, rotated at 5 MiB, keeping 5 files.
- **Extension hook.** `run_with_extension` registers the app's Tauri plugins and managed state, and
  refuses a name or type that is already taken.

## Requirements

- Rust 1.100 or later (edition 2024).
- Tauri v2: `tauri` 2.13 with the `tray-icon` and `image-png` features, and `tauri-build` 2.8.
- The [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/).
- A window labelled `main`.

## Install

```toml
[dependencies]
nolishido-shell = "0.1"
tauri = { version = "2.13", features = ["tray-icon", "image-png"] }

[build-dependencies]
tauri-build = "2.8"
```

## Quick start

Declare `app_info` in `build.rs`:

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(&["app_info"])),
    )?;
    Ok(())
}
```

Grant it to the `main` window in `capabilities/main.json`:

```json
{
  "identifier": "main",
  "windows": ["main"],
  "permissions": ["allow-app-info"]
}
```

Fragment of `tauri.conf.json`: the window must be labelled `main`, and the content security policy is
yours to set (the shell sets none):

```json
{
  "productName": "My App",
  "identifier": "com.example.myapp",
  "app": {
    "windows": [{ "label": "main", "title": "My App", "visible": false }],
    "security": {
      "csp": "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self' data:; connect-src ipc: http://ipc.localhost; object-src 'none'; base-uri 'none'; frame-ancestors 'none'"
    }
  }
}
```

Pass your Tauri context and two icon sets (template and contrast, six PNGs each) to `run_with` in
`src/main.rs`, with the icons under `icons/tray/<state>.png` and `icons/tray/contrast/<state>.png`:

```rust
use nolishido_shell::tray_icons::{StateIcons, TrayIcons};

const TEMPLATE: StateIcons = StateIcons {
    idle: include_bytes!("../icons/tray/idle.png"),
    thinking: include_bytes!("../icons/tray/thinking.png"),
    success: include_bytes!("../icons/tray/success.png"),
    warning: include_bytes!("../icons/tray/warning.png"),
    error: include_bytes!("../icons/tray/error.png"),
    awaiting_signature: include_bytes!("../icons/tray/awaiting-signature.png"),
};

const CONTRAST: StateIcons = StateIcons {
    idle: include_bytes!("../icons/tray/contrast/idle.png"),
    thinking: include_bytes!("../icons/tray/contrast/thinking.png"),
    success: include_bytes!("../icons/tray/contrast/success.png"),
    warning: include_bytes!("../icons/tray/contrast/warning.png"),
    error: include_bytes!("../icons/tray/contrast/error.png"),
    awaiting_signature: include_bytes!("../icons/tray/contrast/awaiting-signature.png"),
};

fn main() -> Result<(), tauri::Error> {
    let icons = TrayIcons { template: TEMPLATE, contrast: CONTRAST };
    nolishido_shell::run_with(tauri::generate_context!(), icons)
}
```

The [`apps/core/desktop`](https://github.com/nelomr/nolishido/tree/main/apps/core/desktop) app is a complete
example, including `tauri.conf.json` and the capability.

## Extending

`run_with_extension` hands your closure a `ShellExtension`. `plugin` registers a Tauri plugin and
`manage` registers a managed state value; nothing else is exposed. Fragment, with `MyState` declared by
the app:

```rust
#[derive(Default)]
struct MyState {
    launches: u32,
}

nolishido_shell::run_with_extension(tauri::generate_context!(), icons, |extension| {
    extension.manage(MyState::default())
})
```

A plugin name or a state type that is already registered (the shell's own plugins, Tauri's built-in
plugin names or an earlier registration) is refused with an `ExtensionRefusal` inside
`tauri::Error::Setup`, before the app is built.

To use your own builder or runtime, call `build_shell_with_extension` (or `build_shell`) and run the app
yourself with `window_events::on_run_event`. To change the tray state at run time, call
`tray::set_tray_state`. Fragment:

```rust
use nolishido_shell::tray::set_tray_state;
use nolishido_shell::tray_state::TrayState;

fn busy(app: &tauri::AppHandle) -> tauri::Result<()> {
    set_tray_state(app, TrayState::Thinking)
}
```

## API overview

The full reference is on [docs.rs](https://docs.rs/nolishido-shell).

| Module                       | Main items                                                                                      |
| ---------------------------- | ----------------------------------------------------------------------------------------------- |
| crate root                   | `run_with`, `run_with_extension`, `build_shell`, `build_shell_with_extension`, `ShellExtension` |
| `extension`                  | `ShellExtension` (`plugin`, `manage`), `ExtensionRefusal` (`PluginNameTaken`, `StateTypeTaken`) |
| `tray_icons`                 | `StateIcons`, `TrayIcons` (`template` and `contrast` sets)                                      |
| `tray_state`                 | `TrayState` (six states, `ALL`, `as_str`, `label`, `icon_file`), `tooltip`                      |
| `tray`                       | `install_tray`, `set_tray_state`                                                                |
| `window_state`               | `restore_main_window`, `save_main_window`, `track_main_window`, `save_tracked_main_window`      |
| `window_geometry`            | Pure geometry: `decode`, `encode`, `select_display`, `fit_to_work_area`, `plan_restore`         |
| `window_events`              | `on_run_event`, `on_menu_event`, `focus_main_window`                                            |
| `single_instance`, `logging` | `single_instance::plugin`, `logging::log_plugin`, `logging::log_startup`                        |

## Behaviour and configuration

The shell fixes:

- the window label `main`;
- the window state file `main-window-state.json` in the app config directory;
- the log file name `nolishido`, rotated at 5 MiB with 5 files kept, at Debug level in debug builds and
  Info in release builds;
- the single command `app_info`.

Your app configures the rest: `tauri.conf.json` (product name, identifier, window and content security
policy), the capabilities and the tray icons.

## Security notes

- IPC is deny by default: the shell registers one command, and your app declares it in `build.rs` and
  grants it per window.
- An extension cannot replace the shell's setup or command handler.
- The content security policy belongs to the app's `tauri.conf.json`; the shell does not set one.
- To report a vulnerability, follow
  [SECURITY.md](https://github.com/nelomr/nolishido/blob/main/SECURITY.md).

## Stability

Versions are 0.x: the public API may break in a minor release. See the
[semver policy](https://github.com/nelomr/nolishido/blob/main/docs/semver.md) and the
[changelog](https://github.com/nelomr/nolishido/blob/main/CHANGELOG.md).

## Contributing

Pull requests are not accepted; see
[CONTRIBUTING.md](https://github.com/nelomr/nolishido/blob/main/CONTRIBUTING.md).

## Licence

[MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE); see also
[NOTICE](https://github.com/nelomr/nolishido/blob/main/NOTICE) and
[TRADEMARK.md](https://github.com/nelomr/nolishido/blob/main/TRADEMARK.md).
