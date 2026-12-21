// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Minimal reader of the `[package] versioned_files` array of knope.toml (Node has no TOML parser).
// It accepts only plain string paths, `{ path = "Cargo.lock", dependency = "<name>" }` and
// `{ path = "Cargo.toml", dependency = "<name>" }` entries, exactly one `versioned_files` line and
// only under the `[package]` table, and throws on anything else, so a test built on it fails loudly
// instead of passing silently.

export type KnopeVersionedFiles = {
  readonly plainPaths: readonly string[];
  readonly cargoLockDependencies: readonly string[];
  readonly cargoTomlDependencies: readonly string[];
};

const PLAIN_ENTRY = /^"([^"]+)",?$/u;
const LOCK_ENTRY = /^\{ path = "Cargo\.lock", dependency = "([^"]+)" \},?$/u;
const TOML_ENTRY = /^\{ path = "Cargo\.toml", dependency = "([^"]+)" \},?$/u;
const VERSIONED_FILES_KEY = /^\s*versioned_files\s*=/u;
const TABLE_HEADER = /^\[{1,2}[^[\]]+\]{1,2}$/u;

/** The index of the only `versioned_files` line: none or several throw. */
const versionedFilesLine = (lines: readonly string[]): number => {
  const matches = lines.flatMap((line, index) => (VERSIONED_FILES_KEY.test(line) ? [index] : []));
  const [only] = matches;
  if (matches.length !== 1 || only === undefined) {
    throw new Error(
      `knope.toml: expected exactly one \`versioned_files\` line, found ${matches.length}`,
    );
  }
  return only;
};

/** Throws unless the nearest table header above line `index` is `[package]`. */
const requirePackageTable = (lines: readonly string[], index: number): void => {
  const header = lines
    .slice(0, index)
    .map((line) => line.trim())
    .findLast((line) => TABLE_HEADER.test(line));
  if (header !== "[package]") {
    throw new Error(
      `knope.toml: \`versioned_files\` sits under ${header ?? "no table"}, not [package]`,
    );
  }
};

const arrayLines = (toml: string): string[] => {
  const lines = toml.split("\n");
  const start = versionedFilesLine(lines);
  requirePackageTable(lines, start);
  if (lines[start]?.trim() !== "versioned_files = [") {
    throw new Error("knope.toml: no `versioned_files = [` array found");
  }
  const end = lines.findIndex((line, index) => index > start && line.trim() === "]");
  if (end === -1) {
    throw new Error("knope.toml: the `versioned_files` array is not closed");
  }
  return lines
    .slice(start + 1, end)
    .map((line) => line.trim())
    .filter((line) => line !== "" && !line.startsWith("#"));
};

export const readKnopeVersionedFiles = (toml: string): KnopeVersionedFiles => {
  const plainPaths: string[] = [];
  const cargoLockDependencies: string[] = [];
  const cargoTomlDependencies: string[] = [];
  for (const entry of arrayLines(toml)) {
    const plain = PLAIN_ENTRY.exec(entry);
    const lock = LOCK_ENTRY.exec(entry);
    const manifest = TOML_ENTRY.exec(entry);
    if (plain?.[1] !== undefined) {
      plainPaths.push(plain[1]);
    } else if (lock?.[1] !== undefined) {
      cargoLockDependencies.push(lock[1]);
    } else if (manifest?.[1] !== undefined) {
      cargoTomlDependencies.push(manifest[1]);
    } else {
      throw new Error(`knope.toml: unsupported versioned_files entry: ${entry}`);
    }
  }
  return { plainPaths, cargoLockDependencies, cargoTomlDependencies };
};
