// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Pure union of the outcomes of every run: no I/O, no `node:` import.
// Input is `mutants.out/outcomes.json` of cargo-mutants 27.1.0: `outcomes[]`, each with `scenario`
// (`"Baseline"` or `{ "Mutant": { "name": ..., ... } }`) and `summary` (`SummaryOutcome`).
// A mutant caught in any run is caught; otherwise it is unviable if any run found it unviable (code
// compiled only with a feature is missed in the default run, where it is compiled out, and unviable in
// the feature run); otherwise missed if any run missed it, failed or succeeded; else timeout.

/** cargo-mutants 27.1.0 `SummaryOutcome`. */
export type MutantSummary =
  | "Success"
  | "CaughtMutant"
  | "MissedMutant"
  | "Unviable"
  | "Failure"
  | "Timeout";

/** One mutant of one run: its cargo-mutants name (`file:line:col: replace ...`) and summary. */
export interface MutantOutcome {
  readonly name: string;
  readonly summary: MutantSummary;
}

/** The mutant outcomes of one run (the baseline scenario left out). */
export interface RunOutcomes {
  /** `default` or the feature name. */
  readonly label: string;
  readonly mutants: readonly MutantOutcome[];
}

/** The parsed outcomes of one run, or why `outcomes.json` does not have the expected shape. */
export type RunOutcomesResult =
  | { readonly ok: true; readonly outcomes: RunOutcomes }
  | { readonly ok: false; readonly reason: string };

/** The union over every run; each list holds mutant names, sorted. */
export interface UnionSummary {
  /** Distinct mutants over every run. */
  readonly total: number;
  /** Caught in at least one run. */
  readonly caught: readonly string[];
  /** Never caught, never unviable, and missed, `Failure` or `Success` in at least one run. */
  readonly missed: readonly string[];
  /** Never caught, never unviable, never missed, and timed out in at least one run. */
  readonly timeout: readonly string[];
  /** Never caught, and unviable in at least one run. */
  readonly unviable: readonly string[];
}

const SUMMARIES: ReadonlySet<string> = new Set([
  "Success",
  "CaughtMutant",
  "MissedMutant",
  "Unviable",
  "Failure",
  "Timeout",
]);

const isRecord = (value: unknown): value is Readonly<Record<string, unknown>> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const isSummary = (value: unknown): value is MutantSummary =>
  typeof value === "string" && SUMMARIES.has(value);

/** The entries of `outcomes`, or `undefined` when it is not an array. */
const entriesOf = (outcomes: unknown): readonly unknown[] | undefined =>
  Array.isArray(outcomes) ? outcomes : undefined;

/** The mutant name of a `{ "Mutant": { "name": ... } }` scenario, or `undefined`. */
const mutantNameOf = (scenario: unknown): string | undefined => {
  const mutant = isRecord(scenario) ? scenario["Mutant"] : undefined;
  const name = isRecord(mutant) ? mutant["name"] : undefined;
  return typeof name === "string" && name !== "" ? name : undefined;
};

/** One `outcomes[]` entry: the baseline, a mutant outcome, or `undefined` when malformed. */
const readEntry = (entry: unknown): MutantOutcome | "baseline" | undefined => {
  if (!isRecord(entry)) {
    return undefined;
  }
  if (entry["scenario"] === "Baseline") {
    return "baseline";
  }
  const name = mutantNameOf(entry["scenario"]);
  const summary = entry["summary"];
  return name !== undefined && isSummary(summary) ? { name, summary } : undefined;
};

/** Reads the mutant outcomes of one run from its parsed `outcomes.json`. */
export const readRunOutcomes = (label: string, json: unknown): RunOutcomesResult => {
  const entries = entriesOf(isRecord(json) ? json["outcomes"] : undefined);
  if (entries === undefined) {
    return { ok: false, reason: `run ${label}: outcomes.json has no outcomes array` };
  }
  const mutants: MutantOutcome[] = [];
  for (const [index, entry] of entries.entries()) {
    const read = readEntry(entry);
    if (read === undefined) {
      return {
        ok: false,
        reason: `run ${label}: outcomes[${index}] has no mutant name or summary`,
      };
    }
    if (read !== "baseline") {
      mutants.push(read);
    }
  }
  return { ok: true, outcomes: { label, mutants } };
};

type UnionBucket = "caught" | "missed" | "timeout" | "unviable";

/** Every summary each mutant got, over every run. */
const summariesByMutant = (runs: readonly RunOutcomes[]): Map<string, Set<MutantSummary>> => {
  const byMutant = new Map<string, Set<MutantSummary>>();
  for (const { name, summary } of runs.flatMap((run) => run.mutants)) {
    const summaries = byMutant.get(name) ?? new Set<MutantSummary>();
    summaries.add(summary);
    byMutant.set(name, summaries);
  }
  return byMutant;
};

/**
 * The union bucket of one mutant: caught if any run caught it; otherwise unviable if any run found it
 * unviable; otherwise missed if any run left it uncaught (`MissedMutant`, `Failure` or `Success`);
 * otherwise it timed out in at least one run.
 */
const bucketOf = (summaries: ReadonlySet<MutantSummary>): UnionBucket => {
  if (summaries.has("CaughtMutant")) {
    return "caught";
  }
  if (summaries.has("Unviable")) {
    return "unviable";
  }
  if (summaries.has("MissedMutant") || summaries.has("Failure") || summaries.has("Success")) {
    return "missed";
  }
  return "timeout";
};

/** The union of every run's outcomes. */
export const uniteOutcomes = (runs: readonly RunOutcomes[]): UnionSummary => {
  const buckets: Record<UnionBucket, string[]> = {
    caught: [],
    missed: [],
    timeout: [],
    unviable: [],
  };
  const byMutant = summariesByMutant(runs);
  for (const [name, summaries] of byMutant) {
    buckets[bucketOf(summaries)].push(name);
  }
  const sorted = (names: string[]): string[] => names.toSorted();
  return {
    total: byMutant.size,
    caught: sorted(buckets.caught),
    missed: sorted(buckets.missed),
    timeout: sorted(buckets.timeout),
    unviable: sorted(buckets.unviable),
  };
};

/** True when the union leaves no missed and no timed-out mutant. */
export const isUnionClean = (summary: UnionSummary): boolean =>
  summary.missed.length === 0 && summary.timeout.length === 0;

/** The printed union summary. */
export const formatUnionSummary = (summary: UnionSummary): string =>
  [
    `union over every run: ${summary.total} mutants, ${summary.caught.length} caught, ` +
      `${summary.missed.length} missed, ${summary.timeout.length} timeout, ` +
      `${summary.unviable.length} unviable`,
    ...summary.missed.map((name) => `MISSED   ${name}`),
    ...summary.timeout.map((name) => `TIMEOUT  ${name}`),
  ].join("\n");
