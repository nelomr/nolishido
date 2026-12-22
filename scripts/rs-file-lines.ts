#!/usr/bin/env node
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Clippy has no file-length lint: fail when a .rs file under crates/, apps/ or fuzz/ exceeds 600 code lines
// (blank lines and `//` comment lines excluded), matching the TS max-lines gate.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const LIMIT = 600;
const ROOTS = ["crates", "apps", "fuzz"];
const SKIP = new Set(["target", "node_modules", "dist"]);

const rustFiles = (dir: string): string[] =>
  readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    if (SKIP.has(entry.name)) return [];
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return rustFiles(path);
    return entry.name.endsWith(".rs") ? [path] : [];
  });

const codeLines = (file: string): number =>
  readFileSync(file, "utf8")
    .split("\n")
    .filter((line) => line.trim() !== "" && !line.trim().startsWith("//")).length;

const existing = ROOTS.filter((root) => {
  try {
    return readdirSync(root).length >= 0;
  } catch {
    return false;
  }
});
const over = existing.flatMap(rustFiles).filter((file) => codeLines(file) > LIMIT);
for (const file of over) console.error(`rs-file-lines: ${file} has more than ${LIMIT} code lines`);
process.exit(over.length === 0 ? 0 : 1);
