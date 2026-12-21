// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { readdirSync, readFileSync } from "node:fs";

import { describe, expect, it } from "vite-plus/test";

import {
  decideBinary,
  parseRootKeyId,
  secretReferences,
  TEST_BUILD_MARKER,
} from "../release-guard/decision.ts";

const WORKFLOWS_DIR = new URL("../../.github/workflows/", import.meta.url);

const ROOT_KEY_ID = "0123456789abcdef".repeat(4);
const OTHER_ROOT_KEY_ID = "fedcba9876543210".repeat(4);

const binaryOf = (...parts: readonly string[]): Uint8Array =>
  new TextEncoder().encode(`\u007fELF\u0000\u0001${parts.join("\u0000.rodata\u0000")}\u0000end`);

const workflowStep = (line: string): string => `name: release
on: workflow_dispatch
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - name: Build
        ${line}
        run: pnpm build
`;

const FORBIDDEN_FORMS: Readonly<Record<string, string>> = {
  "secrets dot access": workflowStep("env: { ROOT_KEY: '${{ secrets.ROOT_SIGNING_KEY }}' }"),
  "vars dot access": workflowStep("env: { RELEASE_KEY: '${{ vars.RELEASE_SIGNING_KEY }}' }"),
  "secrets index access": workflowStep("env: { MINISIGN: \"${{ secrets['MINISIGN_KEY'] }}\" }"),
  "whole secrets context": workflowStep("env: { ALL: '${{ toJSON(secrets) }}' }"),
  "bare if expression": workflowStep("if: secrets.MACOS_SIGNING_CERT != ''"),
  "different case": workflowStep("env: { OPS: '${{ Secrets.OPERATIONS_KEY }}' }"),
};

const GITHUB_TOKEN_ONLY = workflowStep("env: { GH_TOKEN: '${{ secrets.GITHUB_TOKEN }}' }");

describe("release guard", () => {
  it("Binary built with the test cfg is refused", () => {
    const binary = binaryOf("filler", ROOT_KEY_ID, "filler", TEST_BUILD_MARKER);

    expect(decideBinary(binary, ROOT_KEY_ID)).toEqual({
      pass: false,
      reasons: [expect.stringContaining(TEST_BUILD_MARKER)],
    });
  });

  it("Binary without the Nolishido root is refused", () => {
    const binary = binaryOf("filler", OTHER_ROOT_KEY_ID, "filler");

    expect(decideBinary(binary, ROOT_KEY_ID)).toEqual({
      pass: false,
      reasons: [expect.stringContaining(ROOT_KEY_ID)],
    });
  });

  it("Release binary with the Nolishido root and no test marker passes", () => {
    const binary = binaryOf("filler", ROOT_KEY_ID, "filler");

    expect(decideBinary(binary, ROOT_KEY_ID)).toEqual({ pass: true, reasons: [] });
  });

  it("Workflows reference no signing secret", () => {
    const unreportedForms = Object.entries(FORBIDDEN_FORMS)
      .filter(([, text]) => secretReferences(text).length === 0)
      .map(([form]) => form);
    expect(unreportedForms).toEqual([]);
    expect(secretReferences(GITHUB_TOKEN_ONLY)).toEqual([]);

    const publicWorkflows = readdirSync(WORKFLOWS_DIR).filter((name) => name.endsWith(".yml"));
    const referencing = publicWorkflows.filter(
      (name) => secretReferences(readFileSync(new URL(name, WORKFLOWS_DIR), "utf8")).length > 0,
    );
    expect(referencing).toEqual([]);
  });

  it("Root key id that is not 64 lowercase hex is refused as usage", () => {
    expect(parseRootKeyId("")).toBeNull();
    expect(parseRootKeyId(ROOT_KEY_ID.slice(1))).toBeNull();
    expect(parseRootKeyId(`${ROOT_KEY_ID}x`)).toBeNull();
    expect(parseRootKeyId(`x${ROOT_KEY_ID}`)).toBeNull();
    expect(parseRootKeyId(ROOT_KEY_ID.toUpperCase())).toBeNull();
    expect(parseRootKeyId("g".repeat(64))).toBeNull();
    expect(parseRootKeyId(ROOT_KEY_ID)).toBe(ROOT_KEY_ID);
  });
});
