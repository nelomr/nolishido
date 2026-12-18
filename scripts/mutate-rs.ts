#!/usr/bin/env node
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Runs cargo-mutants on the diff only (human decision 2026-12-18): `pnpm mutate:rs --package <crate>
// --base <git-ref> [--features <name>]...`. A run never re-mutates code an earlier run cleared.
// Thin adapter: calls git and cargo, writes the diff and the run outputs under `os.tmpdir()`, and lets
// `./mutate-rs/*` parse, assemble, plan and unite. Exit 0 when the union is clean or there is no
// mutant, 1 when a mutant is missed or timed out in the union, 2 on a refused argument, an empty diff
// or a tool error.
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { type MutateRsArguments, parseMutateRsArguments } from "./mutate-rs/arguments.ts";
import { assembleDiff } from "./mutate-rs/diff-assembly.ts";
import {
  countListedMutants,
  type MutationRun,
  planMutationRuns,
} from "./mutate-rs/mutation-runs.ts";
import {
  formatUnionSummary,
  isUnionClean,
  readRunOutcomes,
  type RunOutcomes,
  uniteOutcomes,
} from "./mutate-rs/outcome-union.ts";

/** cargo-mutants exit codes that still leave a complete `outcomes.json`: clean, missed, timeout. */
const CARGO_MUTANTS_RESULT_CODES: readonly number[] = [0, 2, 3];

/** `GIT_OPTIONAL_LOCKS=0` keeps `git diff` from refreshing (writing) the index. */
const GIT_ENV = { ...process.env, GIT_OPTIONAL_LOCKS: "0" };

const fail = (reason: string): never => {
  console.error(`mutate:rs: ${reason}`);
  process.exit(2);
};

/** Runs `command args` from `cwd` and returns its stdout; any status outside `okStatuses` fails. */
const capture = (
  command: string,
  args: readonly string[],
  cwd: string,
  okStatuses: readonly number[] = [0],
): string => {
  const result = spawnSync(command, args, {
    cwd,
    env: GIT_ENV,
    encoding: "utf8",
    maxBuffer: 512 * 1024 * 1024,
  });
  if (result.error !== undefined || result.status === null || !okStatuses.includes(result.status)) {
    fail(`${command} ${args.join(" ")} failed: ${result.error?.message ?? result.stderr.trim()}`);
  }
  return result.stdout;
};

/** The working-tree diff against `base` plus every untracked file as a new-file diff. */
const collectDiff = (base: string, root: string): string | null => {
  const tracked = capture("git", ["diff", "--no-color", "--no-ext-diff", base, "--"], root);
  const untracked = capture("git", ["ls-files", "--others", "--exclude-standard", "-z"], root)
    .split("\0")
    .filter((file) => file !== "")
    .map((file) =>
      // Exit 1 means "the files differ", the expected outcome; 0 is an empty new file.
      capture(
        "git",
        ["diff", "--no-color", "--no-ext-diff", "--no-index", "--", "/dev/null", file],
        root,
        [0, 1],
      ),
    );
  return assembleDiff(tracked, untracked);
};

/** Runs one plan and reads its outcomes right away, before a later run can reuse its directory. */
const runPlan = (plan: MutationRun, root: string): RunOutcomes => {
  mkdirSync(plan.outputDir, { recursive: true });
  const result = spawnSync("cargo", plan.runArgs, { cwd: root, stdio: "inherit" });
  if (result.error !== undefined || !CARGO_MUTANTS_RESULT_CODES.includes(result.status ?? -1)) {
    fail(`cargo ${plan.runArgs.join(" ")} failed with status ${result.status ?? "none"}`);
  }
  const outcomesPath = join(plan.outputDir, "mutants.out", "outcomes.json");
  let json: unknown;
  try {
    json = JSON.parse(readFileSync(outcomesPath, "utf8"));
  } catch (error) {
    fail(`cannot read ${outcomesPath}: ${String(error)}`);
  }
  const read = readRunOutcomes(plan.label, json);
  return read.ok ? read.outcomes : fail(read.reason);
};

/** Plans, lists, runs and unites; returns the process exit code. */
const mutateDiff = (args: MutateRsArguments): number => {
  const root = capture("git", ["rev-parse", "--show-toplevel"], process.cwd()).trim();
  const diff = collectDiff(args.base, root) ?? fail(`the diff against ${args.base} is empty`);
  const workDir = mkdtempSync(join(tmpdir(), "mutate-rs-"));
  const diffPath = join(workDir, "diff.patch");
  writeFileSync(diffPath, diff);
  console.log(`mutate:rs: diff and run outputs under ${workDir}`);

  const plans = planMutationRuns(args, diffPath, join(workDir, "out"));
  const counted = plans.map((plan) => ({
    plan,
    count: countListedMutants(capture("cargo", plan.listArgs, root)),
  }));
  for (const { plan, count } of counted) {
    console.log(`mutate:rs: run ${plan.label}: ${count} mutants in the diff`);
  }
  // A run with no mutant adds nothing to the union, so it is not started.
  const toRun = counted.filter(({ count }) => count > 0).map(({ plan }) => plan);
  if (toRun.length === 0) {
    return 0;
  }
  const summary = uniteOutcomes(toRun.map((plan) => runPlan(plan, root)));
  console.log(formatUnionSummary(summary));
  return isUnionClean(summary) ? 0 : 1;
};

const parsed = parseMutateRsArguments(process.argv.slice(2));
if (!parsed.ok) {
  fail(parsed.reason);
} else {
  process.exit(mutateDiff(parsed.arguments));
}
