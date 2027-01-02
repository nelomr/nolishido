<div align="center">

<img src=".github/assets/banner.svg" alt="Nolishido Core" width="100%">

<h1>Nolishido Core</h1>

<p>A neutral Tauri desktop shell library, with the UI and pack packages that go with it.</p>

[![crates.io](https://img.shields.io/crates/v/nolishido-shell?style=flat-square)](https://crates.io/crates/nolishido-shell)
[![npm](https://img.shields.io/npm/v/@nolishido/ui?style=flat-square&label=npm)](https://www.npmjs.com/package/@nolishido/ui)
[![CI](https://img.shields.io/github/actions/workflow/status/nelomr/nolishido/ci.yml?style=flat-square&label=CI)](https://github.com/nelomr/nolishido/actions/workflows/ci.yml)
[![Licence](https://img.shields.io/badge/licence-MPL--2.0-blue?style=flat-square)](LICENSE)
![Node](https://img.shields.io/badge/node-%3E%3D26-5fa04e?style=flat-square)
![pnpm](https://img.shields.io/badge/pnpm-12.29.0-f69220?style=flat-square)
![TypeScript](https://img.shields.io/badge/TypeScript-strict-3178c6?style=flat-square)
![Rust](https://img.shields.io/badge/rust-1.100.1-dea584?style=flat-square)
![Conventional Commits](https://img.shields.io/badge/Conventional%20Commits-1.0.0-fe5196?style=flat-square)
![Last commit](https://img.shields.io/github/last-commit/nelomr/nolishido?style=flat-square)

[Developer guide](https://docs.nolishido.com) | [What it solves](#what-it-solves) | [Contents](#contents) | [Quick start](#quick-start) | [Extending](#extending) | [Signed formats](#signed-formats) | [Status](#status) | [Licence](#licence)

</div>

> [!IMPORTANT]
> Versions are 0.x. The public API of any crate or package may break in a minor release until the ports
> settle. See [docs/semver.md](docs/semver.md).

## What it solves

A desktop app that lives in the system tray needs the same groundwork every time. This core provides it
once, as a Rust library crate, so an app only supplies its icons, its Tauri context and its own commands.

- **Tray with states.** A tray app has to show what it is doing without opening a window. The shell
  keeps a closed set of six states (`idle`, `thinking`, `success`, `warning`, `error`,
  `awaiting_signature`), each with its own icon and tooltip, in a template variant for macOS and a
  contrast variant for Windows and Linux.
- **Single instance.** Two copies of a tray app fight over the same data. A second launch focuses the
  running main window instead of starting another process.
- **Window state.** Users expect the window where they left it. The shell saves and restores the main
  window geometry and checks it against the connected displays.
- **Close to tray.** Closing the main window hides it and the app keeps running; the tray menu shows or quits
  the app, by its name.
- **Deny-by-default IPC.** The frontend is untrusted. Each app declares its own commands, and each
  command is granted per window through Tauri capabilities. The shell registers two commands:
  `app_info`, which returns the identity of the running app, and `report_ui_error`, which writes an
  unexpected error of a window to the log, with no field for its message.
- **Content security policy.** The Nolishido Core app ships a strict CSP: no remote scripts, local
  resources only.
- **Logging.** Logs go to the app log directory only, rotated at 5 MiB, keeping the current file and the last 5.

## Contents

<!-- #region packages -->

| Item                      | Kind        | What it is                                                                                       |
| ------------------------- | ----------- | ------------------------------------------------------------------------------------------------ |
| `nolishido-shell`         | Rust crate  | The shell library: tray, window state, single instance, logging, `run_with`.                     |
| `nolishido-trust`         | Rust crate  | Trust chain for signed metadata: root metadata, envelopes, publishers list and registry index.   |
| `nolishido-updater`       | Rust crate  | Signed updates for Tauri apps: release manifest, timestamp, root chain and artifact check.       |
| `nolishido-pack`          | Rust crate  | VerticalPack format: install and load checks, checked catalog, requests and answers.             |
| `nolishido-engine`        | Rust crate  | Guard of the text that a person writes, and plan of a question, shown before it is sent.         |
| `nolishido-https-client`  | Rust crate  | HTTPS client with rules that cannot be turned off, for a host of the build or one given by data. |
| `nolishido-plan-executor` | Rust crate  | Sends the request of a plan to the host of its pack, and ends its run.                           |
| `nolishido-vault`         | Rust crate  | Master keys and signing keys in the OS keychain, and the key of each file.                       |
| `nolishido-store`         | Rust crate  | One encrypted SQLite file per module, with its migrations runner.                                |
| `nolishido-x402`          | Rust crate  | Reads and writes the messages of x402, a protocol to pay for a request.                          |
| Nolishido Core app        | Tauri app   | A thin runnable app over the library. Unpublished; it lives in this repository.                  |
| `@nolishido/ui`           | npm package | Design system: tokens, base styles, fonts, Vue components and a window frame with its sidebar.   |
| `@nolishido/pack-sdk`     | npm package | Pack contract: schema, signed-pack validator and signature policy.                               |

<!-- #endregion packages -->

```mermaid
flowchart LR
    App["Your app (composition root)"] -->|"run_with / run_with_extension"| Shell["nolishido-shell"]
    Shell --> Tray["Tray and states"]
    Shell --> Window["Window state"]
    Shell --> Single["Single instance"]
    Shell --> Log["Logging"]
    App -->|"plugins and state"| Ext["ShellExtension"]
    Ext --> Shell
    Shell --> Tauri["Tauri v2"]
```

## Quick start

Add the crate and `tauri` to your app, declare the commands you use (`app_info`, `report_ui_error`) in
`build.rs`, grant each to the windows that call it, and pass your Tauri context and tray icons to `run_with`:

```sh
cargo add nolishido-shell
cargo add tauri@2 --features tray-icon,image-png
cargo add tauri-build@2 --build
```

`report_ui_error` needs 0.5 or later. With 0.4, leave it out of `build.rs` and of the capability.

```rust
use nolishido_shell::tray_icons::{StateIcons, TrayIcons};

const ICONS: StateIcons = StateIcons {
    idle: include_bytes!("../icons/idle.png"),
    thinking: include_bytes!("../icons/thinking.png"),
    success: include_bytes!("../icons/success.png"),
    warning: include_bytes!("../icons/warning.png"),
    error: include_bytes!("../icons/error.png"),
    awaiting_signature: include_bytes!("../icons/awaiting-signature.png"),
};

fn main() -> Result<(), tauri::Error> {
    let icons = TrayIcons { template: ICONS, contrast: ICONS };
    nolishido_shell::run_with(tauri::generate_context!(), icons)
}
```

The Nolishido Core app in [`apps/core/desktop`](apps/core/desktop) is a complete example, including
`build.rs`, `tauri.conf.json` and the capabilities.

## Extending

`run_with_extension` hands your closure a `ShellExtension`. It registers Tauri plugins and managed
state, and nothing else. A plugin name or a state type that the shell already registered is refused
with an `ExtensionRefusal` before the app is built.

```rust
nolishido_shell::run_with_extension(tauri::generate_context!(), icons, |extension| {
    extension.manage(MyState::default())
})
```

## Signed formats

`nolishido-trust`, `nolishido-updater`, `nolishido-pack` and `@nolishido/pack-sdk` share one signed
envelope. Its trust model is TUF's (roles, thresholds, root rotation, expiry, anti-rollback, a timestamp
role), but the documents are not TUF metadata: they sign exact bytes with the DSSE pre-authentication encoding instead
of canonical JSON, and every signing key signs twice, with Ed25519 and with ML-DSA-65, both required.
[docs/architecture/signatures.md](docs/architecture/signatures.md) explains each difference, why the
signatures are hybrid, what this gives up, and when the formats would become TUF-compatible.

## Status

The versioning policy is in [docs/semver.md](docs/semver.md), and the changes per release are in [CHANGELOG.md](CHANGELOG.md).

## Relation to the official app

The closed-source official Nolishido app builds on this core.

## Security, contributing and trademark

- What the signed formats and the updater protect against, and what stays open:
  [threat model](docs/security/threat-model.md).
- How the crates are checked, and how to run each check: [docs/testing.md](docs/testing.md).
- Report vulnerabilities as described in [SECURITY.md](SECURITY.md).
- Pull requests are not accepted; see [CONTRIBUTING.md](CONTRIBUTING.md).
- The name and logos are covered by [TRADEMARK.md](TRADEMARK.md).

## Licence

[MPL-2.0](LICENSE); see also [NOTICE](NOTICE). The MPL disclaims warranty and liability to the extent
the law allows (sections 6 and 7).

The fonts (OFL-1.1) and the icons (ISC, and MIT for those derived from Feather) of `@nolishido/ui` are not
under the MPL: see its [THIRD-PARTY-NOTICES.md](packages/core/ui/THIRD-PARTY-NOTICES.md).
