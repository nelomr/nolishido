#!/usr/bin/env node
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
// Thin adapter of the process-reference guard: gathers the files to scan (the arguments, else every
// tracked file plus the untracked ones git does not ignore), then lets `./process-references/find.ts`
// decide. Each finding is printed on stderr as `path:line: match`; the exit code is 1 on any finding.
import { execFileSync } from "node:child_process";
import { readFileSync, statSync } from "node:fs";
import { relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { findProcessReferences, type SourceFile } from "./process-references/find.ts";

const root = fileURLToPath(new URL("../", import.meta.url));

const gitPaths = (...options: string[]): string[] =>
  execFileSync("git", ["ls-files", ...options], {
    cwd: root,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
  })
    .split("\n")
    .filter(Boolean);

const candidatePaths = (): string[] => [
  ...new Set([...gitPaths(), ...gitPaths("--others", "--exclude-standard")]),
];

const repoPath = (argument: string): string =>
  relative(root, resolve(root, argument)).split("\\").join("/");

const isFile = (path: string): boolean =>
  statSync(resolve(root, path), { throwIfNoEntry: false })?.isFile() === true;

const readSource = (path: string): SourceFile[] =>
  isFile(path) ? [{ path, text: readFileSync(resolve(root, path), "utf8") }] : [];

const arguments_ = process.argv.slice(2);
const paths = arguments_.length > 0 ? arguments_.map(repoPath) : candidatePaths();
const findings = findProcessReferences(paths.flatMap(readSource));
for (const { path, line, match } of findings) {
  console.error(`${path}:${line}: ${match}`);
}
process.exit(findings.length === 0 ? 0 : 1);
