// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Pure release-only decision: no I/O, no clock, no `node:` import.
// The adapter `scripts/release-only.ts` gathers the inputs; this module only decides.

/** Parent and HEAD text of one release file; `null` when the file does not exist on that side. */
export interface ReleaseFileTexts {
  readonly parent: string | null;
  readonly head: string | null;
}

/** One `push` run of a workflow on `main`, as the GitHub API reports it. */
export interface WorkflowRun {
  readonly headSha: string;
  /** `completed`, `in_progress`, `queued`, ... */
  readonly status: string;
  /** `success`, `failure`, ... ; `null` while the run has not completed. */
  readonly conclusion: string | null;
}

/** The `ci.yml` push runs on `main`, newest first. */
export type WorkflowRuns = readonly WorkflowRun[];

export interface ReleaseOnlyInput {
  /** Paths of `git diff --name-only --no-renames <parent>..HEAD`. */
  readonly changedPaths: readonly string[];
  /** Texts of the changed versioned files, keyed by path. */
  readonly files: Readonly<Record<string, ReleaseFileTexts>>;
  /** Texts at HEAD of every versioned file, keyed by path (changed or not). */
  readonly headVersionedFiles: Readonly<Record<string, string>>;
  readonly headSha: string;
  readonly runs: WorkflowRuns;
}

export interface ReleaseOnlyResult {
  readonly releaseOnly: boolean;
  /** `null` when release-only; otherwise the first failed condition. */
  readonly reason: string | null;
}

const CARGO_TOML = "Cargo.toml";
const CARGO_LOCK = "Cargo.lock";

/** The private release-file table of one repository (the knope `versioned_files`). */
export interface ReleaseFileTable {
  readonly packageJsons: readonly string[];
  readonly cargoLockEntries: readonly string[];
  /** Names of the `[workspace.dependencies.<name>]` tables of Cargo.toml whose `version` is versioned. */
  readonly workspaceDependencies: readonly string[];
}

/** The files that carry the app version: the table's package.json paths, Cargo.toml and Cargo.lock. */
export const versionedFiles = (table: ReleaseFileTable): string[] => [
  ...table.packageJsons,
  CARGO_TOML,
  CARGO_LOCK,
];

/** The paths a release diff may change besides `.changeset/*`: the versioned files and the changelog. */
const releaseFiles = (table: ReleaseFileTable): ReadonlySet<string> =>
  new Set([...versionedFiles(table), "CHANGELOG.md"]);

/**
 * A versioned file split into its version values and everything else. Versions are kept as quoted
 * literals (`"0.2.0"`), so a missing or non-string package.json version never equals a Cargo one.
 */
interface Reading {
  readonly versions: readonly string[];
  readonly rest: string;
}

type Reader = (text: string) => Reading | null;

/** The parsed JSON copied into a record (a non-object gives an empty or indexed one); null if invalid. */
const parseRecord = (text: string): Record<string, unknown> | null => {
  try {
    const parsed: unknown = JSON.parse(text);
    return Object.assign({}, parsed);
  } catch {
    return null;
  }
};

// knope rewrites only the value of `version` and keeps the key order, so the rest compares as text.
const readPackage: Reader = (text) => {
  const record = parseRecord(text);
  if (record === null) return null;
  const { version, ...rest } = record;
  return { versions: [JSON.stringify(version)], rest: JSON.stringify(rest) };
};

/** Each anchor ends at `version = `; its value runs to the end of that line and leaves the rest. */
const anchoredReader =
  (anchors: readonly string[]): Reader =>
  (text) => {
    const versions: string[] = [];
    let rest = text;
    for (const anchor of anchors) {
      const [, after] = rest.split(anchor);
      if (after === undefined) return null;
      const value = after.slice(0, after.indexOf("\n"));
      versions.push(value);
      rest = rest.replace(anchor + value, anchor);
    }
    return { versions, rest };
  };

const lockEntry = (name: string): string => `[[package]]\nname = "${name}"\nversion = `;

const workspaceDependency = (name: string): string =>
  `[workspace.dependencies.${name}]\nversion = `;

const readersOf = (table: ReleaseFileTable): ReadonlyMap<string, Reader> =>
  new Map<string, Reader>([
    ...table.packageJsons.map((path): [string, Reader] => [path, readPackage]),
    [
      CARGO_TOML,
      anchoredReader([
        "[workspace.package]\nversion = ",
        ...table.workspaceDependencies.map(workspaceDependency),
      ]),
    ],
    [CARGO_LOCK, anchoredReader(table.cargoLockEntries.map(lockEntry))],
  ]);

const checkPaths = (input: ReleaseOnlyInput, table: ReleaseFileTable): string | null => {
  if (input.changedPaths.length === 0) return "the diff is empty";
  const allowed = releaseFiles(table);
  const outsider = input.changedPaths.find(
    (path) => !allowed.has(path) && !path.startsWith(".changeset/"),
  );
  return outsider === undefined ? null : `${outsider} is not a release file`;
};

const checkChangedFile = (
  path: string,
  reader: Reader,
  texts: ReleaseFileTexts | undefined,
): string | null => {
  if (texts?.parent == null || texts.head === null) {
    return `${path} has no parent or HEAD text`;
  }
  const before = reader(texts.parent);
  const after = reader(texts.head);
  if (before === null || after === null) return `${path} does not parse`;
  return before.rest === after.rest ? null : `${path} changes more than its version`;
};

const checkChangedFiles = (
  input: ReleaseOnlyInput,
  readers: ReadonlyMap<string, Reader>,
): string | null => {
  const files = new Map(Object.entries(input.files));
  for (const path of input.changedPaths) {
    const reader = readers.get(path);
    const reason = reader === undefined ? null : checkChangedFile(path, reader, files.get(path));
    if (reason !== null) return reason;
  }
  return null;
};

interface LabelledVersion {
  readonly path: string;
  readonly version: string;
}

const labelledVersions = (
  input: ReleaseOnlyInput,
  readers: ReadonlyMap<string, Reader>,
): LabelledVersion[] | string => {
  const texts = new Map(Object.entries(input.headVersionedFiles));
  const labelled: LabelledVersion[] = [];
  for (const [path, reader] of readers) {
    const text = texts.get(path);
    const reading = text === undefined ? null : reader(text);
    if (reading === null) return `${path} is unreadable at HEAD`;
    labelled.push(...reading.versions.map((version) => ({ path, version })));
  }
  return labelled;
};

const checkVersions = (
  input: ReleaseOnlyInput,
  readers: ReadonlyMap<string, Reader>,
): string | null => {
  const labelled = labelledVersions(input, readers);
  if (typeof labelled === "string") return labelled;
  const distinct = new Set(labelled.map((entry) => entry.version));
  if (distinct.size === 1 && !distinct.has('""')) return null;
  const listed = labelled.map((entry) => `${entry.path} ${entry.version}`);
  return `versions are not one same non-empty version: ${listed.join()}`;
};

const checkGreen = (input: ReleaseOnlyInput): string | null => {
  const previous = input.runs.find((candidate) => candidate.headSha !== input.headSha);
  const green = previous?.status === "completed" && previous.conclusion === "success";
  return green ? null : "main was not green before HEAD for ci.yml";
};

export const decideReleaseOnly = (
  input: ReleaseOnlyInput,
  table: ReleaseFileTable,
): ReleaseOnlyResult => {
  const readers = readersOf(table);
  const reason =
    checkPaths(input, table) ??
    checkChangedFiles(input, readers) ??
    checkVersions(input, readers) ??
    checkGreen(input);
  return { releaseOnly: reason === null, reason };
};
