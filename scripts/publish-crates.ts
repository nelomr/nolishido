// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Thin adapter of the crate publish plan: gathers the workspace members (cargo metadata) and the
// crates.io sparse index, lets `./publish-crates/plan.ts` decide, then runs `cargo publish`. A crate that
// the index does not know is only named in a notice: its first publication is by hand. Exit 0 on
// success or nothing to publish, 1 when `cargo publish` fails, 2 on a tool error (fail closed, nothing
// is published): a bad argument, a failing cargo metadata, a network error, a timeout or an unexpected
// index status.
import { execFileSync, spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";

import {
  type CrateIndex,
  type CrateMember,
  cratesToPublish,
  cratesWaiting,
} from "./publish-crates/plan.ts";

const root = fileURLToPath(new URL("../", import.meta.url));
const INDEX_URL = "https://index.crates.io";
const FETCH_TIMEOUT_MS = 30_000;
const USER_AGENT = "nolishido-publish-crates";
const LINE_BREAK = /\r?\n/;
const KNOWN_FLAGS = new Set(["--dry-run", "--allow-dirty"]);

type Options = { readonly dryRun: boolean; readonly allowDirty: boolean };

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const parseJson = (text: string, source: string): unknown => {
  try {
    return JSON.parse(text);
  } catch (error) {
    throw new Error(`${source}: ${error instanceof Error ? error.message : "bad JSON"}`);
  }
};

/** Any unknown argument is a tool error. */
const parseOptions = (args: readonly string[]): Options => {
  const unknown = args.find((arg) => !KNOWN_FLAGS.has(arg));
  if (unknown !== undefined) throw new Error(`unknown argument ${unknown}`);
  return { dryRun: args.includes("--dry-run"), allowDirty: args.includes("--allow-dirty") };
};

/** `publish: null` is any registry; `publish: []` (`publish = false`) is none. */
const cratePublishable = (publish: unknown, name: string): boolean => {
  if (publish === null) return true;
  if (!Array.isArray(publish)) throw new Error(`unexpected cargo metadata publish of ${name}`);
  return publish.length > 0;
};

const toMember = (value: unknown): CrateMember => {
  if (!isRecord(value) || typeof value.name !== "string" || typeof value.version !== "string") {
    throw new Error("unexpected cargo metadata package");
  }
  return {
    name: value.name,
    version: value.version,
    publishable: cratePublishable(value.publish, value.name),
  };
};

const cargoMembers = (): CrateMember[] => {
  const output = execFileSync("cargo", ["metadata", "--format-version", "1", "--no-deps"], {
    cwd: root,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
    stdio: ["ignore", "pipe", "pipe"],
  });
  const metadata = parseJson(output, "cargo metadata");
  if (!isRecord(metadata) || !Array.isArray(metadata.packages)) {
    throw new Error("unexpected cargo metadata shape");
  }
  return metadata.packages.map((pkg: unknown) => toMember(pkg));
};

/** Sparse index path: 1 -> `1/`, 2 -> `2/`, 3 -> `3/<c1>/`, else `<c1c2>/<c3c4>/`; the name is lowercase. */
const indexUrl = (name: string): string => {
  const lower = name.toLowerCase();
  if (lower.length <= 2) return `${INDEX_URL}/${lower.length}/${lower}`;
  if (lower.length === 3) return `${INDEX_URL}/3/${lower[0]}/${lower}`;
  return `${INDEX_URL}/${lower.slice(0, 2)}/${lower.slice(2, 4)}/${lower}`;
};

/** Newline-delimited JSON: the `vers` of every line (yanked versions count as present). */
const indexVersions = (body: string, name: string): string[] =>
  body
    .split(LINE_BREAK)
    .filter((line) => line.trim() !== "")
    .map((line) => {
      const entry = parseJson(line, `index of ${name}`);
      if (!isRecord(entry) || typeof entry.vers !== "string") {
        throw new Error(`unexpected index line of ${name}`);
      }
      return entry.vers;
    });

/** `undefined` is a 404 (not published); any other status than 200 is a tool error. */
const fetchVersions = async (name: string): Promise<string[] | undefined> => {
  const response = await fetch(indexUrl(name), {
    headers: { "User-Agent": USER_AGENT },
    signal: AbortSignal.timeout(FETCH_TIMEOUT_MS),
  });
  if (response.status === 404) return undefined;
  if (response.status !== 200) throw new Error(`index of ${name} answered ${response.status}`);
  return indexVersions(await response.text(), name);
};

const fetchIndex = async (members: readonly CrateMember[]): Promise<CrateIndex> => {
  const index = new Map<string, readonly string[]>();
  for (const member of members.filter((candidate) => candidate.publishable)) {
    const versions = await fetchVersions(member.name);
    if (versions !== undefined) index.set(member.name, versions);
  }
  return index;
};

const publishArgs = (names: readonly string[], options: Options): string[] => [
  "publish",
  ...(options.dryRun ? ["--dry-run"] : []),
  ...(options.allowDirty ? ["--allow-dirty"] : []),
  ...names.flatMap((name) => ["-p", name]),
];

/** Exit code of `cargo publish` with inherited stdio; a cargo that cannot start is a tool error. */
const cargoPublish = (names: readonly string[], options: Options): number => {
  const result = spawnSync("cargo", publishArgs(names, options), { cwd: root, stdio: "inherit" });
  if (result.error !== undefined) throw result.error;
  return result.status === 0 ? 0 : 1;
};

const main = async (): Promise<number> => {
  const options = parseOptions(process.argv.slice(2));
  const members = cargoMembers();
  const index = await fetchIndex(members);
  for (const name of cratesWaiting(members, index)) {
    process.stdout.write(
      `::notice::${name} is not on crates.io: its first publication is by hand\n`,
    );
  }
  const names = cratesToPublish(members, index);
  if (names.length === 0) {
    process.stdout.write("publish-crates: nothing to publish\n");
    return 0;
  }
  if (options.dryRun) process.stdout.write(names.map((name) => `${name}\n`).join(""));
  return cargoPublish(names, options);
};

try {
  process.exitCode = await main();
} catch (error) {
  process.stderr.write(`publish-crates: ${error instanceof Error ? error.message : "error"}\n`);
  process.exitCode = 2;
}
