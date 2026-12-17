// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Thin adapter of the release-only check (task 5.6): gathers git and GitHub inputs, then lets
// `./release-only/decision.ts` decide. Prints `release_only=true|false` on stdout and the reason as a
// `::notice::` on stderr; any error means `false`, so verification runs in full.
import { execFileSync } from "node:child_process";
import { parseArgs } from "node:util";

import {
  decideReleaseOnly,
  versionedFiles,
  type ReleaseFileTexts,
  type ReleaseOnlyInput,
  type WorkflowRun,
} from "./release-only/decision.ts";
import { RELEASE_FILE_TABLE } from "./release-only/release-files.ts";

const SHA = /^[0-9a-f]{40}$/;
const REPOSITORY = /^[\w.-]+\/[\w.-]+$/;

const git = (...args: string[]): string =>
  execFileSync("git", args, {
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
    stdio: ["ignore", "pipe", "ignore"],
  });

const gitText = (ref: string, path: string): string | null => {
  try {
    return git("show", `${ref}:${path}`);
  } catch {
    return null;
  }
};

const parentFromArgs = (): string => {
  const { values } = parseArgs({ options: { parent: { type: "string" } } });
  if (values.parent === undefined || !SHA.test(values.parent)) {
    throw new Error("--parent must be a 40-hex commit SHA");
  }
  return values.parent;
};

const changedPathsSince = (parent: string): string[] =>
  git("diff", "--name-only", "--no-renames", parent, "HEAD").split("\n").filter(Boolean);

const changedVersionedTexts = (
  parent: string,
  changedPaths: readonly string[],
): Record<string, ReleaseFileTexts> =>
  Object.fromEntries(
    changedPaths
      .filter((path) => versionedFiles(RELEASE_FILE_TABLE).includes(path))
      .map((path) => [path, { parent: gitText(parent, path), head: gitText("HEAD", path) }]),
  );

const headVersionedTexts = (): Record<string, string> =>
  Object.fromEntries(
    versionedFiles(RELEASE_FILE_TABLE).flatMap((path) => {
      const text = gitText("HEAD", path);
      return text === null ? [] : [[path, text]];
    }),
  );

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const toRun = (value: unknown): WorkflowRun => {
  if (!isRecord(value) || typeof value.head_sha !== "string" || typeof value.status !== "string") {
    throw new Error("unexpected workflow run payload");
  }
  const conclusion = typeof value.conclusion === "string" ? value.conclusion : null;
  return { headSha: value.head_sha, status: value.status, conclusion };
};

const authorizedRequest = (): [string, RequestInit] => {
  const token = process.env.GITHUB_TOKEN ?? "";
  const repository = process.env.GITHUB_REPOSITORY ?? "";
  if (token === "" || !REPOSITORY.test(repository)) {
    throw new Error("GITHUB_TOKEN or repository missing");
  }
  const api = process.env.GITHUB_API_URL ?? "https://api.github.com";
  const query = "branch=main&event=push&per_page=30";
  return [
    `${api}/repos/${repository}/actions/workflows/ci.yml/runs?${query}`,
    {
      headers: {
        Accept: "application/vnd.github+json",
        Authorization: `Bearer ${token}`,
        "X-GitHub-Api-Version": "2022-11-28",
      },
    },
  ];
};

const pushRunsOnMain = async (): Promise<WorkflowRun[]> => {
  const response = await fetch(...authorizedRequest());
  if (!response.ok) throw new Error(`GitHub API answered ${response.status} for ci.yml`);
  const body: unknown = await response.json();
  if (!isRecord(body) || !Array.isArray(body.workflow_runs)) {
    throw new Error("unexpected GitHub API body for ci.yml");
  }
  return body.workflow_runs.map((run: unknown) => toRun(run));
};

const gatherInput = async (parent: string): Promise<ReleaseOnlyInput> => {
  const changedPaths = changedPathsSince(parent);
  return {
    changedPaths,
    files: changedVersionedTexts(parent, changedPaths),
    headVersionedFiles: headVersionedTexts(),
    headSha: git("rev-parse", "HEAD").trim(),
    runs: await pushRunsOnMain(),
  };
};

const report = (releaseOnly: boolean, reason: string): void => {
  process.stdout.write(`release_only=${releaseOnly}\n`);
  if (reason !== "") process.stderr.write(`::notice::${reason.replaceAll(/\s+/g, " ")}\n`);
};

try {
  const result = decideReleaseOnly(await gatherInput(parentFromArgs()), RELEASE_FILE_TABLE);
  report(result.releaseOnly, result.reason ?? "");
} catch (error) {
  report(false, `release-only check failed: ${error instanceof Error ? error.message : "error"}`);
}
