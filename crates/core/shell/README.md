# nolishido-shell

Neutral Tauri v2 desktop shell library: tray with states, window state, single instance, logging and
an extension hook for app plugins and state.

## Install

```toml
[dependencies]
nolishido-shell = "0.1"
```

## Use

```rust
// `context` comes from `tauri::generate_context!()` and `icons` is a `TrayIcons` value.
nolishido_shell::run_with(context, icons)?;
```

See the [repository README](https://github.com/nelomr/nolishido#readme) for a complete example.

## Licence

[MPL-2.0](https://github.com/nelomr/nolishido/blob/main/LICENSE)
