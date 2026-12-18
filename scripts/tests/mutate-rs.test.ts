// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { describe, expect, it } from "vite-plus/test";

import { type MutateRsArguments, parseMutateRsArguments } from "../mutate-rs/arguments.ts";
import { assembleDiff } from "../mutate-rs/diff-assembly.ts";
import { countListedMutants, planMutationRuns } from "../mutate-rs/mutation-runs.ts";
import {
  isUnionClean,
  type MutantSummary,
  readRunOutcomes,
  type RunOutcomes,
  type UnionSummary,
  uniteOutcomes,
} from "../mutate-rs/outcome-union.ts";

const REQUIRED = ["--package", "nolishido-trust", "--base", "main"];

const DIFF_PATH = "/tmp/mutate-rs/diff.patch";
const OUTPUT_ROOT = "/tmp/mutate-rs/out";

const MUTANT_A = "crates/core/trust/src/a.rs:10:5: replace a -> bool with true";
const MUTANT_B = "crates/core/trust/src/b.rs:20:9: replace == with != in b";

const reasonOf = (argv: readonly string[]): string => {
  const result = parseMutateRsArguments(argv);
  return result.ok ? "" : result.reason;
};

const planFor = (features: readonly string[]) => {
  const args: MutateRsArguments = { crate: "nolishido-trust", base: "main", features };
  return planMutationRuns(args, DIFF_PATH, OUTPUT_ROOT);
};

const run = (label: string, mutants: ReadonlyArray<[string, MutantSummary]>): RunOutcomes => ({
  label,
  mutants: mutants.map(([name, summary]) => ({ name, summary })),
});

const union = (overrides: Partial<UnionSummary>): UnionSummary => ({
  total: 1,
  caught: [],
  missed: [],
  timeout: [],
  unviable: [],
  ...overrides,
});

// The shape of cargo-mutants 27.1.0 `mutants.out/outcomes.json`, trimmed to the fields that matter.
const mutantEntry = (name: string, summary: MutantSummary) => ({
  scenario: {
    Mutant: {
      name,
      package: "nolishido-trust",
      file: name.slice(0, name.indexOf(":")),
      replacement: "true",
      genre: "FnValue",
    },
  },
  summary,
  log_path: "log/mutant.log",
  diff_path: "diff/mutant.diff",
  phase_results: [],
});

const outcomesJson = {
  outcomes: [
    {
      scenario: "Baseline",
      summary: "Success",
      log_path: "log/baseline.log",
      diff_path: null,
      phase_results: [],
    },
    mutantEntry(MUTANT_A, "CaughtMutant"),
    mutantEntry(MUTANT_B, "MissedMutant"),
  ],
  total_mutants: 2,
  missed: 1,
  caught: 1,
  timeout: 0,
  unviable: 0,
  success: 0,
  cargo_mutants_version: "27.1.0",
};

describe("mutate:rs arguments", () => {
  it("accepts --package and --base", () => {
    expect(parseMutateRsArguments(REQUIRED)).toEqual({
      ok: true,
      arguments: { crate: "nolishido-trust", base: "main", features: [] },
    });
  });

  it("keeps repeated --features in the order given", () => {
    const result = parseMutateRsArguments([...REQUIRED, "--features", "b", "--features", "a"]);

    expect(result.ok && result.arguments.features).toEqual(["b", "a"]);
  });

  it.each([
    ["-f", ["-f", "src/a.rs"]],
    ["--file", ["--file", "src/a.rs"]],
    ["--in-diff", ["--in-diff", "other.diff"]],
    ["--re", ["--re", "replace"]],
    ["--exclude", ["--exclude", "src/a.rs"]],
    ["--", ["--", "--list"]],
    ["stray-positional", ["stray-positional"]],
  ])("refuses %s with a reason that names it", (name, extra) => {
    expect(reasonOf([...REQUIRED, ...extra])).toContain(name);
  });

  it.each([
    ["--package", ["--base", "main"]],
    ["--base", ["--package", "nolishido-trust"]],
  ])("refuses a missing %s", (name, argv) => {
    expect(reasonOf(argv)).toContain(name);
  });

  it.each([
    ["--package", ["--base", "main", "--package"]],
    ["--base", ["--package", "nolishido-trust", "--base"]],
    ["--features", [...REQUIRED, "--features"]],
  ])("refuses %s with no value", (name, argv) => {
    expect(reasonOf(argv)).toContain(name);
  });
});

describe("mutate:rs diff assembly", () => {
  it("concatenates the tracked diff and the untracked new-file diffs", () => {
    const tracked = "diff --git a/src/a.rs b/src/a.rs\n+tracked\n";
    const untracked = [
      "diff --git a/src/n.rs b/src/n.rs\n+new one\n",
      "diff --git a/src/m.rs b/src/m.rs\n+new two\n",
    ];

    const diff = assembleDiff(tracked, untracked) ?? "";

    expect(diff.indexOf("+tracked")).toBeGreaterThanOrEqual(0);
    expect(diff.indexOf("+new one")).toBeGreaterThan(diff.indexOf("+tracked"));
    expect(diff.indexOf("+new two")).toBeGreaterThan(diff.indexOf("+new one"));
  });

  it("keeps the untracked new-file diffs when the tracked diff is empty", () => {
    expect(assembleDiff("", ["diff --git a/src/n.rs b/src/n.rs\n+new\n"]) ?? "").toContain("+new");
  });

  it("is null when every part is empty or whitespace", () => {
    expect(assembleDiff(" \n", ["", "\n\t"])).toBeNull();
  });
});

describe("mutate:rs run plan", () => {
  it("runs the default features first, then one run per feature in order", () => {
    expect(planFor(["z-feature", "a-feature"]).map((r) => r.label)).toEqual([
      "default",
      "z-feature",
      "a-feature",
    ]);
  });

  it("lists the diff mutants of the package, with --features on a feature run", () => {
    const [defaultRun, featureRun] = planFor(["third-party-roots"]);

    expect(defaultRun?.listArgs).toEqual([
      "mutants",
      "--list",
      "--in-diff",
      DIFF_PATH,
      "--package",
      "nolishido-trust",
    ]);
    expect(featureRun?.listArgs).toEqual([
      "mutants",
      "--list",
      "--in-diff",
      DIFF_PATH,
      "--package",
      "nolishido-trust",
      "--features",
      "third-party-roots",
    ]);
  });

  it("runs on the diff only and writes each run under its own label", () => {
    const [defaultRun, featureRun] = planFor(["third-party-roots"]);

    expect(defaultRun?.runArgs).toEqual([
      "mutants",
      "--in-diff",
      DIFF_PATH,
      "--package",
      "nolishido-trust",
      "-o",
      `${OUTPUT_ROOT}/default`,
    ]);
    expect(featureRun?.runArgs).toEqual([
      "mutants",
      "--in-diff",
      DIFF_PATH,
      "--package",
      "nolishido-trust",
      "--features",
      "third-party-roots",
      "-o",
      `${OUTPUT_ROOT}/third-party-roots`,
    ]);
    expect(featureRun?.outputDir).toBe(`${OUTPUT_ROOT}/third-party-roots`);
  });

  it("labels a feature with a slash by replacing it with a dash, keeping the feature name", () => {
    const [, featureRun] = planFor(["dep/feature"]);

    expect(featureRun?.label).toBe("dep-feature");
    expect(featureRun?.outputDir).toBe(`${OUTPUT_ROOT}/dep-feature`);
    expect(featureRun?.runArgs).toContain("dep/feature");
  });

  it("counts one listed mutant per non-empty line", () => {
    expect(countListedMutants(`${MUTANT_A}\n\n${MUTANT_B}\n`)).toBe(2);
  });
});

describe("mutate:rs run outcomes", () => {
  it("reads each mutant's name and summary, leaving the baseline out", () => {
    expect(readRunOutcomes("default", outcomesJson)).toEqual({
      ok: true,
      outcomes: {
        label: "default",
        mutants: [
          { name: MUTANT_A, summary: "CaughtMutant" },
          { name: MUTANT_B, summary: "MissedMutant" },
        ],
      },
    });
  });

  it.each([
    ["no outcomes array", { outcomes: "none" }],
    [
      "a mutant without a name",
      { outcomes: [{ scenario: { Mutant: {} }, summary: "CaughtMutant" }] },
    ],
    ["a mutant without a summary", { outcomes: [{ scenario: { Mutant: { name: MUTANT_A } } }] }],
  ])("refuses an outcomes file with %s", (_case, json) => {
    expect(readRunOutcomes("default", json).ok).toBe(false);
  });
});

describe("mutate:rs outcome union", () => {
  it("counts a mutant missed in the default run and caught in the feature run as caught", () => {
    const summary = uniteOutcomes([
      run("default", [[MUTANT_A, "MissedMutant"]]),
      run("third-party-roots", [[MUTANT_A, "CaughtMutant"]]),
    ]);

    expect(summary.caught).toEqual([MUTANT_A]);
    expect(summary.missed).toEqual([]);
  });

  it("counts a mutant missed in the default run and unviable in the feature run as unviable", () => {
    const summary = uniteOutcomes([
      run("default", [[MUTANT_A, "MissedMutant"]]),
      run("third-party-roots", [[MUTANT_A, "Unviable"]]),
    ]);

    expect(summary.unviable).toEqual([MUTANT_A]);
    expect(summary.missed).toEqual([]);
  });

  it("counts a mutant never caught nor unviable and missed in one run as missed", () => {
    const summary = uniteOutcomes([
      run("default", [[MUTANT_A, "Timeout"]]),
      run("third-party-roots", [[MUTANT_A, "MissedMutant"]]),
    ]);

    expect(summary.missed).toEqual([MUTANT_A]);
    expect(summary.timeout).toEqual([]);
  });

  it("counts a mutant never caught, unviable nor missed and timed out in one run as timeout", () => {
    const summary = uniteOutcomes([
      run("default", [
        [MUTANT_A, "Timeout"],
        [MUTANT_B, "Timeout"],
      ]),
      run("third-party-roots", [
        [MUTANT_A, "Timeout"],
        [MUTANT_B, "MissedMutant"],
      ]),
    ]);

    expect(summary.timeout).toEqual([MUTANT_A]);
    expect(summary.missed).toEqual([MUTANT_B]);
  });

  it("counts a mutant never caught and unviable in at least one run as unviable", () => {
    const summary = uniteOutcomes([
      run("default", [
        [MUTANT_A, "Timeout"],
        [MUTANT_B, "Unviable"],
      ]),
      run("third-party-roots", [
        [MUTANT_A, "Unviable"],
        [MUTANT_B, "CaughtMutant"],
      ]),
    ]);

    expect(summary.unviable).toEqual([MUTANT_A]);
    expect(summary.timeout).toEqual([]);
    expect(summary.caught).toEqual([MUTANT_B]);
  });

  it("counts a Failure summary as not caught, so the mutant lands in missed", () => {
    const summary = uniteOutcomes([run("default", [[MUTANT_A, "Failure"]])]);

    expect(summary.missed).toEqual([MUTANT_A]);
    expect(summary.caught).toEqual([]);
  });

  it("is clean only when no mutant is missed or timed out", () => {
    expect(isUnionClean(union({ caught: [MUTANT_A], unviable: [MUTANT_B] }))).toBe(true);
    expect(isUnionClean(union({ missed: [MUTANT_A] }))).toBe(false);
    expect(isUnionClean(union({ timeout: [MUTANT_A] }))).toBe(false);
  });
});
