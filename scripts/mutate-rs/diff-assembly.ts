// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Pure assembly of the diff file `cargo mutants --in-diff` reads: no I/O, no `node:` import.
// The adapter gathers `git diff <base>` of the working tree and one
// `git diff --no-index /dev/null <file>` per untracked file; this module only joins them.

/** One diff part ending in a newline, so the next part starts on its own line. */
const terminated = (part: string): string => (part.endsWith("\n") ? part : `${part}\n`);

/** The diff to mutate, or `null` when it is empty (there is nothing to mutate). */
export const assembleDiff = (
  trackedDiff: string,
  untrackedDiffs: readonly string[],
): string | null => {
  const parts = [trackedDiff, ...untrackedDiffs].filter((part) => part.trim() !== "");
  return parts.length === 0 ? null : parts.map(terminated).join("");
};
