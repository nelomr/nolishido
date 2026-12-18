// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Pure plan of the cargo-mutants runs: no I/O, no `node:` import.
// First the default-features run, then one run per `--features` value (G10 union rule of
// `phase-0b-trust-chain`: code that compiles only with a feature is only proven by the feature run).
import type { MutateRsArguments } from "./arguments.ts";

/** The label of the run without `--features`; feature runs are labelled by the feature name. */
export const DEFAULT_RUN_LABEL = "default";

/** One planned cargo-mutants run. */
export interface MutationRun {
  /** `default` or the feature name. */
  readonly label: string;
  /** Arguments after `cargo` for `mutants --list --in-diff <diff> --package <crate> [--features f]`. */
  readonly listArgs: readonly string[];
  /** Arguments after `cargo` for `mutants --in-diff <diff> --package <crate> [--features f] -o <out>`. */
  readonly runArgs: readonly string[];
  /** The `-o` directory; cargo-mutants writes `<outputDir>/mutants.out/outcomes.json`. */
  readonly outputDir: string;
}

/** The run label of a feature: its name with `/` replaced by `-`, so it is one path segment. */
const featureLabel = (feature: string): string => feature.replaceAll("/", "-");

/** One run: the default features when `feature` is `null`, otherwise that feature. */
const planRun = (
  args: MutateRsArguments,
  diffPath: string,
  outputRoot: string,
  feature: string | null,
): MutationRun => {
  const label = feature === null ? DEFAULT_RUN_LABEL : featureLabel(feature);
  const featureArgs = feature === null ? [] : ["--features", feature];
  const scope = ["--in-diff", diffPath, "--package", args.crate, ...featureArgs];
  const outputDir = `${outputRoot}/${label}`;
  return {
    label,
    listArgs: ["mutants", "--list", ...scope],
    runArgs: ["mutants", ...scope, "-o", outputDir],
    outputDir,
  };
};

/** The runs in order, each writing under `<outputRoot>/<label>`. */
export const planMutationRuns = (
  args: MutateRsArguments,
  diffPath: string,
  outputRoot: string,
): MutationRun[] =>
  [null, ...args.features].map((feature) => planRun(args, diffPath, outputRoot, feature));

/** The mutant count of one `cargo mutants --list` output: one mutant per non-empty line. */
export const countListedMutants = (listOutput: string): number =>
  listOutput.split("\n").filter((line) => line.trim() !== "").length;
