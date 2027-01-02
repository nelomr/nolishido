# Testing

Read when: you want to trust these crates, or to change them.

"CI" below is [.github/workflows/ci.yml](../.github/workflows/ci.yml): it runs on pull requests and pushes to
main, and skips the Rust or the web job when no path of that job changed. Run every command from the root of
the repository unless a section says otherwise. Start with `pnpm install` and
`pnpm --filter @nolishido/shell-desktop build`, which the Rust build of the app needs.

## Tests named after the behavior

A test states what must hold, and fails when it no longer does. Rust tests live in `crates/core/*/tests/` and
`apps/core/desktop/src-tauri/tests/`, TypeScript tests in `packages/core/*/tests/`, `apps/core/desktop/tests/`,
`apps/core/guide/tests/` and `scripts/tests/`. For example:

- [a value cannot change the route of a request](../crates/core/pack/tests/catalog_format/values_cannot_change_the_route.rs)
- [the text of a response cannot add a line](../crates/core/pack/tests/catalog_format/response_text_cannot_add_a_line.rs)
- [which texts a catalog may hold](../crates/core/pack/tests/catalog_format/safe_texts.rs)
- [a secret in a value stops the plan of a question](../crates/core/engine/tests/question_plan/every_value_passes_the_guard.rs)
- [how a root of trust is rotated](../crates/core/trust/tests/root_metadata/root_rotation.rs)

CI runs them:

- `cargo nextest run --locked --workspace`
- `cargo nextest run --locked -p nolishido-trust --features third-party-roots`, and the same for `nolishido-pack`
- `cargo nextest run --locked -p nolishido-pack -p nolishido-x402 --features serde_json/arbitrary_precision,serde_json/raw_value`
  (any crate of an app can turn on these features of `serde_json`, and what we read must stay the same)
- `cargo test --locked --doc -p nolishido-pack` (doctests; also `nolishido-trust`, `nolishido-engine`,
  `nolishido-https-client`, `nolishido-plan-executor`, `nolishido-vault`, `nolishido-store` and `nolishido-x402`)
- `pnpm exec vp test`
- `pnpm --filter @nolishido/ui test:page` ([tests in a page](#tests-in-a-page))
- the checks of [the developer guide](#the-developer-guide)

The tests of the OS keychain and of the updater from end to end are started by hand, as GitHub workflows:
`os-keychain-tests.yml` and `updater-e2e.yml`.

## Tests in a page

The components of `@nolishido/ui` are also tried in a real browser, by `packages/core/ui/tests/*.browser.ts`.
`pnpm --filter @nolishido/ui test:page` starts a Google Chrome or Chromium with no window and a new profile,
which it deletes, and fails if there is no browser, if the page is not ready in 60 seconds, if there is no
test or if the browser ends. `CHROME_PATH` names a browser that is not in its usual place in Linux or macOS.

CI has no WebKit of Apple, so what may differ there is tried by hand, in `packages/core/ui`, with
`pnpm exec vp test run --config vite.browser.config.ts` and the page opened in Safari. That run leaves out the
`*.input.browser.ts` tests, which send keys and presses through the protocol of Chrome.

## The developer guide

The guide in `apps/core/guide` is built with VitePress. CI runs these on pull requests and pushes to main:

- `pnpm --filter @nolishido/guide check`: types
- `pnpm --filter @nolishido/guide build`
- `pnpm --filter @nolishido/guide test:page`: the built pages, with their headers, in a browser as in
  [tests in a page](#tests-in-a-page). It does not build, so run it after `build`.
- `pnpm --filter @nolishido/guide exec cf deploy .vitepress/dist --dry-run`: the deploy, only tried. It needs no
  token and uploads nothing.

The build fails, and names the page, if a link leads to a page, a part of a page or a file of the repository
that is not there, or to its issues or pull requests, if the content policy lacks an inline script, or if a
page or style sheet loads something from another host. A failed build still leaves its output behind, which
must not be published.

Each release publishes its guide at https://docs.nolishido.com, once the crates are out and the version is tagged:
the same checks run again on the released commit, the built folder is deployed, and every file online is compared with
it. If any of that fails, the run fails and the release stays as it is. With no Cloudflare credential, or in a fork,
nothing is deployed.

## Golden files and signature vectors

Golden files in `crates/core/trust/tests/golden/` and `crates/core/pack/tests/golden/` fix signed documents,
refusals and answers, so a change of format or of verdict shows as a failure. The Wycheproof vectors in
`third_party/wycheproof/` check the Ed25519 and ML-DSA-65 verification. The native verifier and the wasm one
are both run over shared vectors. CI runs them with the commands above, and after a fresh wasm build:

- `node scripts/build-pack-verifier-wasm.ts` (needs the `wasm-bindgen` CLI at the version of `Cargo.lock`)
- `pnpm exec vp test packages/core/pack-sdk`

## Fuzzing the readers of outside data

The targets in `fuzz/` feed arbitrary bytes to the readers: `envelope`, `root_metadata`, `publishers_list`,
`registry_index`, `release_manifest`, `timestamp`, `root_chain_file`, `update_record`, `pack_manifest`,
`answer_response`, `payment_required` and `settlement_response`. CI only checks that they compile; fuzzing is done by
hand. Install the tool once with
`cargo install --locked cargo-fuzz --version 0.13.2`; the nightly of `fuzz/rust-toolchain.toml` is installed
on first use. Then, from `fuzz/` (`cargo fuzz list` names the targets):

```sh
cp ../Cargo.lock Cargo.lock   # fuzz the versions that ship
mkdir -p corpus/envelope
cargo fuzz run envelope corpus/envelope seeds/envelope -- -max_total_time=600 -max_len=65536 -timeout=10
```

libFuzzer begins with inputs of the size of the largest seed and grows slowly. `pack_manifest`, `publishers_list`,
`registry_index`, `root_chain_file`, `answer_response`, `payment_required` and `settlement_response` read long inputs,
so run each a second time with `-len_control=0`, which tries every length up to `-max_len` from the start:

```sh
cargo fuzz run pack_manifest corpus/pack_manifest seeds/pack_manifest -- -max_total_time=600 -max_len=65536 -len_control=0 -timeout=10
```

`lim:` in the output is the length in use.

`payment_required` and `settlement_response` take `-max_len=12288`, the most bytes that a header that is read can hold,
in both runs.

For `release_manifest`, `timestamp`, `root_chain_file` and `update_record`, set
`RUSTFLAGS="-Cllvm-args=-asan-globals=0"`, or they may not link.

## Mutation testing

It changes the code on purpose and expects a test to fail. It covers calculation and security code, and is run
by hand.

- Rust, on the files listed in [.cargo/mutants.toml](../.cargo/mutants.toml):
  `cargo mutants --package nolishido-pack`, or only what a change touches:
  `git diff main > ../change.diff && cargo mutants --in-diff ../change.diff --package nolishido-pack`
- TypeScript: `pnpm mutate pack-sdk` (the areas are in `scripts/mutate/areas.ts`)

## Static checks

CI runs these:

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings` (also with `third-party-roots`, and for wasm32)
- `cargo deny check`: advisories, licences and sources of dependencies
- `pnpm exec vp check`: format, lint and types of the TypeScript side
- `node scripts/rs-file-lines.ts`: size of Rust files
- `node scripts/rs-domain-purity.ts`: domain code reaches no I/O, framework or clock
- `node scripts/core-boundary.ts`: what may and may not be in this repository
- `pnpm suppressions`: no lint is switched off without a recorded exception
- `pnpm process-refs`: code does not cite the notes of how it was made

CI also scans the pushed commits for secrets with gitleaks. By hand, `pnpm leaks` scans uncommitted work.

## What this does not prove

That the code is correct. A test covers the cases it names, fuzzing that finds nothing says little, and
mutation testing only asks whether the tests notice a change. None of it is an external audit.
