// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Thin adapter of the core boundary check: gathers the tree (git file list, cargo metadata, pnpm
// workspace manifests, `LICENSE` copies), lets `./core-boundary/scan.ts` decide, then prints one stderr
// line per finding. Exit 0 when clean, 1 on findings, 2 on a tool error (fail closed).
import { execFileSync } from "node:child_process";
import { globSync, lstatSync, readFileSync, readlinkSync } from "node:fs";
import { dirname, join, posix, relative, sep } from "node:path";
import { fileURLToPath } from "node:url";

import {
  scan,
  type Finding,
  type ScanCrate,
  type ScanFile,
  type ScanInput,
  type ScanLicense,
  type ScanPackage,
} from "./core-boundary/scan.ts";
import { CORE_BOUNDARY_TERMS } from "./core-boundary/terms.ts";

const root = fileURLToPath(new URL("../", import.meta.url));
const BINARY_WINDOW = 8192;
const LINE_BREAK = /\r?\n/;
const WORKSPACE_ITEM = /^\s*-\s+(\S.*)$/;
const TOP_LEVEL_KEY = /^[^\s#-]/;

const run = (command: string, args: readonly string[]): string =>
  execFileSync(command, args, {
    cwd: root,
    encoding: "utf8",
    maxBuffer: 64 * 1024 * 1024,
    stdio: ["ignore", "pipe", "pipe"],
  });

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value);

const stringOrNull = (value: unknown): string | null => (typeof value === "string" ? value : null);

const parseJson = (text: string, source: string): unknown => {
  try {
    return JSON.parse(text);
  } catch (error) {
    throw new Error(`${source}: ${error instanceof Error ? error.message : "bad JSON"}`);
  }
};

/** Repo-relative POSIX path of an absolute path; the root itself is `.`. */
const repoPath = (absolute: string): string => {
  const path = relative(root, absolute).split(sep).join("/");
  return path === "" ? "." : path;
};

/** Tracked or untracked, not ignored; `\0`-separated, empty entries dropped, deduplicated. */
const listedPaths = (): string[] => [
  ...new Set(
    run("git", ["ls-files", "-z", "--cached", "--others", "--exclude-standard"])
      .split("\0")
      .filter((entry) => entry !== ""),
  ),
];

const isBinary = (buffer: Buffer): boolean => buffer.subarray(0, BINARY_WINDOW).includes(0);

/** A missing path is skipped; a symlink is its target; any other non-regular entry is a tool error. */
const scanFile = (path: string): ScanFile[] => {
  const absolute = join(root, path);
  const stats = lstatSync(absolute, { throwIfNoEntry: false });
  if (stats === undefined) return [];
  if (stats.isSymbolicLink()) return [{ path, text: readlinkSync(absolute, "utf8") }];
  if (!stats.isFile()) throw new Error(`${path} is not a regular file`);
  const buffer = readFileSync(absolute);
  return isBinary(buffer) ? [] : [{ path, text: buffer.toString("utf8") }];
};

/** `publish: null` is any registry; `publish: []` (`publish = false`) is none. */
const cratePublishable = (publish: unknown, name: string): boolean => {
  if (publish === null) return true;
  if (!Array.isArray(publish)) throw new Error(`unexpected cargo metadata publish of ${name}`);
  return publish.length > 0;
};

const toCrate = (value: unknown): ScanCrate => {
  if (
    !isRecord(value) ||
    typeof value.name !== "string" ||
    typeof value.manifest_path !== "string"
  ) {
    throw new Error("unexpected cargo metadata package");
  }
  return {
    name: value.name,
    publishable: cratePublishable(value.publish, value.name),
    license: stringOrNull(value.license),
    repository: stringOrNull(value.repository),
    dir: repoPath(dirname(value.manifest_path)),
  };
};

const cargoCrates = (): ScanCrate[] => {
  const output = run("cargo", ["metadata", "--format-version", "1", "--no-deps"]);
  const metadata = parseJson(output, "cargo metadata");
  if (!isRecord(metadata) || !Array.isArray(metadata.packages)) {
    throw new Error("unexpected cargo metadata shape");
  }
  return metadata.packages.map((pkg: unknown) => toCrate(pkg));
};

/** The `- <glob>` lines under `packages:` of `pnpm-workspace.yaml`, up to the next top-level key. */
const workspaceGlobs = (text: string): string[] => {
  const lines = text.split(LINE_BREAK);
  const start = lines.findIndex((line) => line.trimEnd() === "packages:");
  if (start < 0) return [];
  const block = lines.slice(start + 1);
  const end = block.findIndex((line) => TOP_LEVEL_KEY.test(line));
  return (end < 0 ? block : block.slice(0, end)).flatMap((line) => {
    const glob = WORKSPACE_ITEM.exec(line)?.[1];
    return glob === undefined ? [] : [glob.trim()];
  });
};

const globManifests = (glob: string): string[] => {
  if (glob.startsWith("!")) throw new Error(`negated workspace glob ${glob} is not supported`);
  return globSync(`${glob}/package.json`, { cwd: root }).map((path) => path.split(sep).join("/"));
};

/** The root `package.json` (pnpm always includes it) plus every workspace glob match. */
const workspaceManifests = (): string[] => {
  const workspace = readFileSync(join(root, "pnpm-workspace.yaml"), "utf8");
  return [...new Set(["package.json", ...workspaceGlobs(workspace).flatMap(globManifests)])];
};

const repositoryUrl = (repository: unknown): string | null => {
  if (typeof repository === "string") return repository;
  return isRecord(repository) ? stringOrNull(repository.url) : null;
};

const toPackage = (manifest: string): ScanPackage => {
  const parsed = parseJson(readFileSync(join(root, manifest), "utf8"), manifest);
  if (!isRecord(parsed) || typeof parsed.name !== "string") {
    throw new Error(`${manifest} has no package name`);
  }
  return {
    name: parsed.name,
    private: parsed.private === true,
    license: stringOrNull(parsed.license),
    repositoryUrl: repositoryUrl(parsed.repository),
    dir: posix.dirname(manifest),
  };
};

/** `<dir>/LICENSE` byte-identical to the root one; a missing file is `false`. */
const sameAsRoot = (dir: string, rootLicense: Buffer): boolean => {
  const path = join(root, dir, "LICENSE");
  if (lstatSync(path, { throwIfNoEntry: false }) === undefined) return false;
  return readFileSync(path).equals(rootLicense);
};

/** One entry per workspace crate and package directory. */
const licenceEntries = (members: readonly { readonly dir: string }[]): ScanLicense[] => {
  const rootLicense = readFileSync(join(root, "LICENSE"));
  return [...new Set(members.map((member) => member.dir))].map((dir) => ({
    dir,
    sameAsRoot: sameAsRoot(dir, rootLicense),
  }));
};

const gatherInput = (): ScanInput => {
  const crates = cargoCrates();
  const packages = workspaceManifests().map(toPackage);
  return {
    terms: CORE_BOUNDARY_TERMS,
    files: listedPaths().flatMap(scanFile),
    crates,
    packages,
    licenses: licenceEntries([...crates, ...packages]),
  };
};

/** `<path>[:<line>] <rule>[ <term>]`; a `denylisted-name` finding carries no term. */
const findingLine = (finding: Finding): string => {
  const line = finding.line === undefined ? "" : `:${finding.line}`;
  const term = finding.term === undefined ? "" : ` ${finding.term}`;
  return `${finding.path}${line} ${finding.rule}${term}\n`;
};

try {
  const findings = scan(gatherInput());
  for (const finding of findings) process.stderr.write(findingLine(finding));
  process.exitCode = findings.length === 0 ? 0 : 1;
} catch (error) {
  process.stderr.write(`core-boundary: ${error instanceof Error ? error.message : "error"}\n`);
  process.exitCode = 2;
}
