// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { describe, expect, it } from "vite-plus/test";

import { findProcessReferences } from "../process-references/find.ts";
import type { SourceFile } from "../process-references/find.ts";

// Every reference is built by concatenation so this file never contains one itself.
const DECISION = "R" + "45";
const GATE = "G" + "7-3";
const OPEN_QUESTION = "OQ" + "1";
const TASK = "task " + "5.7";
const DESIGN = "design" + ".md";
const TASKS = "tasks" + ".md";
const PHASE = "phase" + "-0d";
const GROUP = "group " + "5";
const TOOL = "open" + "spec";

const TS_FILE = "packages/ui/src/blocks.ts";

const file = (path: string, ...lines: string[]): SourceFile => ({
  path,
  text: lines.join("\n") + "\n",
});

describe("findProcessReferences", () => {
  it.each([
    ["a decision id", `// Refused (${DECISION}).`, DECISION],
    ["a gate label", `# Linux only (${GATE}).`, GATE],
    ["an open-question id", `/** See ${OPEN_QUESTION}. */`, OPEN_QUESTION],
    ["a task id", `// Written for ${TASK}.`, TASK],
    ["the design file", `// As in ${DESIGN}.`, DESIGN],
    ["the tasks file", `// As in ${TASKS}.`, TASKS],
    ["a phase", `// A ${PHASE} hook.`, PHASE],
    ["a group", `// Closed in ${GROUP}.`, GROUP],
    ["the spec tool name", `// Driven by ${TOOL} skills.`, TOOL],
  ])("reports a code file naming %s", (_name, line, match) => {
    const files = [file(TS_FILE, "export const a = 1;", "", line)];

    expect(findProcessReferences(files)).toEqual([{ path: TS_FILE, line: 3, text: line, match }]);
  });

  it("reports a reference in a test name", () => {
    const line = `it("refuses a bad key (${DECISION})", () => {});`;

    expect(findProcessReferences([file("scripts/tests/keys.test.ts", line)])).toEqual([
      { path: "scripts/tests/keys.test.ts", line: 1, text: line, match: DECISION },
    ]);
  });

  it("ignores prose and the process directories", () => {
    const line = `Decided in ${DECISION}, ${TASK}, ${DESIGN}, ${TOOL}.`;
    const files = [
      file("docs/process/orchestration.json", line),
      file(`${TOOL}/changes/x/config.yaml`, line),
      file(".claude/settings.json", line),
      file(".changeset/change.json", line),
      file("CLAUDE.md", line),
      file("CHANGELOG.md", line),
      file("knope-change.md", line),
    ];

    expect(findProcessReferences(files)).toEqual([]);
  });

  it("ignores lockfiles and file types that are not code", () => {
    const line = `# ${DECISION} ${TOOL}`;
    const files = [
      file("pnpm-lock.yaml", line),
      file("Cargo.lock", line),
      file("package-lock.json", line),
      file("assets/logo.svg", line),
    ];

    expect(findProcessReferences(files)).toEqual([]);
  });

  it("allows the spec tool as a package, a directory and a quoted path entry", () => {
    const files = [
      file("package.json", `    "@fission-ai/${TOOL}": "catalog:",`),
      file("vite.config.ts", `    ignorePatterns: ["${TOOL}/**", "${TOOL}"],`),
    ];

    expect(findProcessReferences(files)).toEqual([]);
  });

  it("does not take a compiler error code for a decision id", () => {
    const files = [file("crates/trust/src/lib.rs", "/// ```compile_fail,E" + "0599")];

    expect(findProcessReferences(files)).toEqual([]);
  });

  it("does not take a hex literal, a version or a plain word for a reference", () => {
    const files = [
      file(TS_FILE, "const key = 0xE1; const v = '0.5.0'; // grouped, Geography, R&D, Q"),
      file("Cargo.toml", 'name = "group"', "# a tasks list, two phases"),
    ];

    expect(findProcessReferences(files)).toEqual([]);
  });
});
