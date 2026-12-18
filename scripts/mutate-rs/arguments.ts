// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Pure argument parsing of `pnpm mutate:rs` (human decision 2026-12-18): no I/O, no `node:` import.
// Accepted: `--package <crate>` and `--base <git-ref>` (both required), `--features <name>` (repeatable).
// Anything else is refused by name, including `-f`/`--file`, `--in-diff`, `--re`, `--exclude` and
// anything after `--`, so a run always covers exactly the diff against `--base`.

/** The accepted arguments of one `mutate:rs` invocation. */
export interface MutateRsArguments {
  /** The cargo package to mutate (`--package`). */
  readonly crate: string;
  /** The git ref the working-tree diff is taken against (`--base`). */
  readonly base: string;
  /** The `--features` values, in the order given; one extra run each. */
  readonly features: readonly string[];
}

/** The parsed arguments, or why they are refused. */
export type ArgumentsResult =
  | { readonly ok: true; readonly arguments: MutateRsArguments }
  | { readonly ok: false; readonly reason: string };

/** The arguments gathered so far; `null` until the flag is seen. */
interface ArgumentsDraft {
  crate: string | null;
  base: string | null;
  readonly features: string[];
}

const ACCEPTED_FLAGS: ReadonlySet<string> = new Set(["--package", "--base", "--features"]);

/** A value is missing when absent, empty or another option (git refs and crate names never start with `-`). */
const isMissingValue = (value: string | undefined): value is undefined =>
  value === undefined || value === "" || value.startsWith("-");

/** Records one `flag value` pair in `draft`; returns why it is refused, or `null`. */
const recordFlag = (
  draft: ArgumentsDraft,
  flag: string,
  value: string | undefined,
): string | null => {
  if (!ACCEPTED_FLAGS.has(flag)) {
    return `refused argument "${flag}": only --package, --base and --features are accepted, so a run covers exactly the diff against --base`;
  }
  if (isMissingValue(value)) {
    return `${flag} needs a value`;
  }
  if (flag === "--features") {
    draft.features.push(value);
    return null;
  }
  const key = flag === "--package" ? "crate" : "base";
  if (draft[key] !== null) {
    return `${flag} given more than once`;
  }
  draft[key] = value;
  return null;
};

/** The parsed arguments once every pair is recorded, or the first missing required flag. */
const completeArguments = (draft: ArgumentsDraft): ArgumentsResult => {
  if (draft.crate === null) {
    return { ok: false, reason: "missing --package <crate>" };
  }
  if (draft.base === null) {
    return { ok: false, reason: "missing --base <git-ref>" };
  }
  return {
    ok: true,
    arguments: { crate: draft.crate, base: draft.base, features: draft.features },
  };
};

/** Parses `argv` (without the node and script paths). */
export const parseMutateRsArguments = (argv: readonly string[]): ArgumentsResult => {
  const draft: ArgumentsDraft = { crate: null, base: null, features: [] };
  for (let index = 0; index < argv.length; index += 2) {
    const reason = recordFlag(draft, argv[index] ?? "", argv[index + 1]);
    if (reason !== null) {
      return { ok: false, reason };
    }
  }
  return completeArguments(draft);
};
