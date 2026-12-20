// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

export interface SourceFile {
  readonly path: string;
  readonly text: string;
}

export interface Finding {
  readonly path: string;
  readonly line: number;
  readonly text: string;
  readonly match: string;
}

// Source and config files only: prose (`.md`) never matches, so process documents stay free to name the process.
const CODE_EXTENSION = /\.(?:rs|ts|mts|cts|tsx|js|mjs|cjs|vue|toml|ya?ml|json)$/;
const PROCESS_DIRECTORY = /^(?:open[s]pec|docs|\.claude|\.changeset)\//;
const LOCKFILE = /(?:^|\/)(?:pnpm-lock\.yaml|package-lock\.json|yarn\.lock|Cargo\.lock)$/;

// A decision id is a standalone letter-code followed by digits and an optional `-digits`: inside a
// longer word or a hex literal the code has no word boundary, so it never matches. The spec tool's
// name is written `open[s]pec` so this file does not contain it; it is allowed as its scoped package,
// as a directory and as a quoted whole-word path entry in a tool config, and flagged anywhere else.
const DECISION_ID = /\b(?:R|G|OQ|CR|Q|E)\d{1,3}(?:-\d)?\b/u;
const PROCESS_TEXT =
  /\btasks?\s+\d[\d.]*\b|\b(?:design|tasks)\.md\b|\bspecs\/[\w-]+\/spec\.md\b|\b(?:phase|group)[ -]\d+[a-z]?\b|(?<![@/\w"-])open[s]pec\b(?!\/)(?!")/iu;

export const isCodeFile = (path: string): boolean =>
  CODE_EXTENSION.test(path) && !LOCKFILE.test(path) && !PROCESS_DIRECTORY.test(path);

const firstMatch = (line: string): string | undefined =>
  DECISION_ID.exec(line)?.[0] ?? PROCESS_TEXT.exec(line)?.[0];

const fileFindings = (file: SourceFile): Finding[] =>
  file.text.split("\n").flatMap((raw, index) => {
    const match = firstMatch(raw);
    return match === undefined
      ? []
      : [{ path: file.path, line: index + 1, text: raw.trim(), match }];
  });

export function findProcessReferences(files: readonly SourceFile[]): Finding[] {
  return files.filter((file) => isCodeFile(file.path)).flatMap(fileFindings);
}
