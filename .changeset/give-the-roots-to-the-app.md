---
default: minor
---

# Give the app its trust roots, and close the log to other crates

The plugin of `nolishido-updater` now manages `RootChain`, so the other plugins of an app, registered after it, have
the trust roots. `RootChain::in_force` gives those that judge now, and the earlier ones, with no network.
`RootChain::newest` asks the release location for the newest ones and fails when it cannot tell that they are the
newest. It blocks: call it from a blocking task. New with them are the types `VerifiedRoots` and `NewestRootsError`.
`TrustRoot`, `TrustRoots` and `VerifiedRoot` of `nolishido-trust` can be cloned.

The log of `nolishido-shell` no longer has the records of other crates, at any level, Tauri's included: it takes those
of the `nolishido` crates and of the crate of the app. A line that a page writes with the `log` command of
`tauri-plugin-log` has the target `webview`, or one that begins with `webview::`, so it is left out too. `log_plugin`
takes the records of the `nolishido` crates alone; the new `log_plugin_for` also takes those of the crate that it is
given.

`nolishido-updater` logs its failures in its own words, by kind, so the log holds no text of the release host, no path
and no text of the system.
