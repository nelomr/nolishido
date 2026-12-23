#!/usr/bin/env node
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Builds the Rust pack verifier to wasm for `@nolishido/pack-sdk`: `cargo rustc --locked --profile pack-wasm
// -p nolishido-pack --features wasm-exports --target wasm32-unknown-unknown --lib --crate-type cdylib`, then
// `wasm-bindgen --target experimental-nodejs-module --remove-name-section` into the gitignored
// `packages/core/pack-sdk/wasm/`. The crate exports its functions to JavaScript only with the feature
// `wasm-exports`. The crate type is given on the command line because the crate is only an rlib, and cargo
// passes no LTO to a crate that is both. That cargo command alone also gets `--remap-path-prefix`, added to
// the flags the environment holds, so the wasm does not carry the path of the home folder. Refuses to go on
// unless the `wasm-bindgen` CLI is the version `Cargo.lock` holds. The build ends with an error that names
// both numbers when the wasm it wrote is larger than `SIZE_LIMIT`. With `--copy-into-dist` it only copies
// `nolishido_pack_bg.wasm` into `packages/core/pack-sdk/dist/`.
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, readdirSync, readFileSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const ROOT = new URL("../", import.meta.url);
const WASM_DIR = new URL("packages/core/pack-sdk/wasm/", ROOT);
const DIST_DIR = new URL("packages/core/pack-sdk/dist/", ROOT);
const BINARY = "nolishido_pack_bg.wasm";
/** The most bytes the wasm may take. Raising it is a reviewed change. */
const SIZE_LIMIT = 417_000;
const CARGO_OUTPUT = new URL("target/wasm32-unknown-unknown/pack-wasm/nolishido_pack.wasm", ROOT);

const run = (command: string, args: string[], env = process.env): void => {
  execFileSync(command, args, { cwd: fileURLToPath(ROOT), env, stdio: "inherit" });
};

/** What separates the flags of `CARGO_ENCODED_RUSTFLAGS`, so that a flag may hold spaces. */
const FLAG_SEPARATOR = "\u{1f}";

/** The compiler flags the environment holds, read as cargo reads them. */
const inheritedFlags = (): string[] => {
  const encoded = process.env.CARGO_ENCODED_RUSTFLAGS;
  const flags =
    encoded === undefined
      ? (process.env.RUSTFLAGS ?? "").split(" ")
      : encoded.split(FLAG_SEPARATOR);
  return flags.filter((flag) => flag !== "");
};

/** The environment of the build: the home folder reads `home` in the paths the compiler writes. */
const buildEnvironment = (): NodeJS.ProcessEnv => ({
  ...process.env,
  CARGO_ENCODED_RUSTFLAGS: [...inheritedFlags(), `--remap-path-prefix=${homedir()}=home`].join(
    FLAG_SEPARATOR,
  ),
});

/** The `wasm-bindgen` version `Cargo.lock` holds, which the CLI must match. */
const lockedVersion = (): string => {
  const lock = readFileSync(new URL("Cargo.lock", ROOT), "utf8");
  const match = /\nname = "wasm-bindgen"\nversion = "([^"]+)"\n/.exec(lock);
  if (match?.[1] === undefined) {
    throw new Error("Cargo.lock holds no wasm-bindgen package");
  }
  return match[1];
};

/** The version the installed `wasm-bindgen` CLI reports, `null` when it is not on the PATH. */
const installedVersion = (): string | null => {
  try {
    const output = execFileSync("wasm-bindgen", ["--version"], {
      cwd: fileURLToPath(ROOT),
      encoding: "utf8",
    });
    return /^wasm-bindgen (\S+)\s*$/.exec(output)?.[1] ?? null;
  } catch {
    return null;
  }
};

const requireMatchingCli = (): void => {
  const locked = lockedVersion();
  const installed = installedVersion();
  if (installed !== locked) {
    throw new Error(
      `wasm-bindgen CLI ${installed ?? "not found"} does not match Cargo.lock (${locked}): install wasm-bindgen-cli ${locked}`,
    );
  }
};

const requireSizeWithinLimit = (): void => {
  const size = statSync(new URL(BINARY, WASM_DIR)).size;
  if (size > SIZE_LIMIT) {
    throw new Error(`${BINARY} is ${size} bytes, over the limit of ${SIZE_LIMIT} bytes`);
  }
};

const build = (): void => {
  requireMatchingCli();
  const cargoArguments = [
    "rustc",
    "--locked",
    "--profile",
    "pack-wasm",
    "-p",
    "nolishido-pack",
    "--features",
    "wasm-exports",
    "--target",
    "wasm32-unknown-unknown",
    "--lib",
    "--crate-type",
    "cdylib",
  ];
  run("cargo", cargoArguments, buildEnvironment());
  run("wasm-bindgen", [
    "--target",
    "experimental-nodejs-module",
    "--remove-name-section",
    "--out-dir",
    fileURLToPath(WASM_DIR),
    fileURLToPath(CARGO_OUTPUT),
  ]);
  console.log(`Generated in ${fileURLToPath(WASM_DIR)}:`);
  for (const file of readdirSync(WASM_DIR).sort()) {
    console.log(`  ${file}`);
  }
  requireSizeWithinLimit();
};

const copyIntoDist = (): void => {
  mkdirSync(DIST_DIR, { recursive: true });
  copyFileSync(new URL(BINARY, WASM_DIR), new URL(BINARY, DIST_DIR));
  console.log(`Copied ${BINARY} into ${fileURLToPath(DIST_DIR)}`);
};

const { values } = parseArgs({ options: { "copy-into-dist": { type: "boolean" } } });
if (values["copy-into-dist"] === true) {
  copyIntoDist();
} else {
  build();
}
