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

const jobStep = (job: string, line: string): string => `  ${job}:
    runs-on: ubuntu-latest
    steps:
      - name: Build
        ${line}
        run: pnpm build
`;

const workflowOf = (...jobs: readonly string[]): string => `name: release
on: workflow_dispatch
jobs:
${jobs.join("\n")}`;

const FORBIDDEN_FORMS: Readonly<Record<string, string>> = {
  "secrets dot access": "env: { ROOT_KEY: '${{ secrets.ROOT_SIGNING_KEY }}' }",
  "vars dot access": "env: { RELEASE_KEY: '${{ vars.RELEASE_SIGNING_KEY }}' }",
  "secrets index access": "env: { MINISIGN: \"${{ secrets['MINISIGN_KEY'] }}\" }",
  "whole secrets context": "env: { ALL: '${{ toJSON(secrets) }}' }",
  "bare if expression": "if: secrets.MACOS_SIGNING_CERT != ''",
  "different case": "env: { OPS: '${{ Secrets.OPERATIONS_KEY }}' }",
};

const GITHUB_TOKEN_ONLY = "env: { GH_TOKEN: '${{ secrets.GITHUB_TOKEN }}' }";

/** The one workflow and the one job that may name the two secrets of Cloudflare. */
const CI = "ci.yml";
const DEPLOY_JOB = "guide-deploy";

const CLOUDFLARE_SECRETS = ["secrets.CLOUDFLARE_API_TOKEN", "secrets.CLOUDFLARE_ACCOUNT_ID"];
const BOTH_SECRETS =
  "env: { TOKEN: '${{ secrets.CLOUDFLARE_API_TOKEN }}', ID: '${{ secrets.CLOUDFLARE_ACCOUNT_ID }}' }";

/** Other ways to write those two secrets, or names that only look like them. */
const LOOKALIKE_FORMS: Readonly<Record<string, string>> = {
  "a variable": "env: { TOKEN: '${{ vars.CLOUDFLARE_API_TOKEN }}' }",
  "index access": "env: { TOKEN: \"${{ secrets['CLOUDFLARE_API_TOKEN'] }}\" }",
  "different case": "env: { TOKEN: '${{ secrets.cloudflare_api_token }}' }",
  "longer name": "env: { TOKEN: '${{ secrets.CLOUDFLARE_API_TOKEN_OLD }}' }",
};

/** The forms that the guard lets through when a step of that job of `ci.yml` has them. */
const unreportedIn = (job: string, forms: Readonly<Record<string, string>>): string[] =>
  Object.entries(forms)
    .filter(([, line]) => {
      const text = workflowOf(jobStep(job, line));
      return secretReferences({ fileName: CI, text }).length === 0;
    })
    .map(([form]) => form);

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

  it("Workflows reference no secret but those that deploy the guide", () => {
    expect(unreportedIn("build", FORBIDDEN_FORMS)).toEqual([]);
    const text = workflowOf(jobStep("build", GITHUB_TOKEN_ONLY));
    expect(secretReferences({ fileName: CI, text })).toEqual([]);

    // GitHub runs the files of both extensions.
    const publicWorkflows = readdirSync(WORKFLOWS_DIR).filter((name) => /\.ya?ml$/.test(name));
    const referencing = publicWorkflows.filter((fileName) => {
      const workflow = { fileName, text: readFileSync(new URL(fileName, WORKFLOWS_DIR), "utf8") };
      return secretReferences(workflow).length > 0;
    });
    expect(referencing).toEqual([]);
  });

  it("Job that deploys the guide names the two secrets of Cloudflare", () => {
    const text = workflowOf(jobStep("build", "if: always()"), jobStep(DEPLOY_JOB, BOTH_SECRETS));

    expect(secretReferences({ fileName: CI, text })).toEqual([]);
  });

  it("Secrets of Cloudflare in another job are refused", () => {
    const deploy = jobStep(DEPLOY_JOB, "if: always()");
    const build = jobStep("build", BOTH_SECRETS);

    expect({
      before: secretReferences({ fileName: CI, text: workflowOf(build, deploy) }),
      after: secretReferences({ fileName: CI, text: workflowOf(deploy, build) }),
    }).toEqual({ before: CLOUDFLARE_SECRETS, after: CLOUDFLARE_SECRETS });
  });

  it("Secrets of Cloudflare for the whole workflow are refused", () => {
    const jobs = workflowOf(jobStep(DEPLOY_JOB, "if: always()"));

    expect({
      "before the jobs": secretReferences({ fileName: CI, text: `${BOTH_SECRETS}\n${jobs}` }),
      "after the jobs": secretReferences({ fileName: CI, text: `${jobs}${BOTH_SECRETS}\n` }),
    }).toEqual({ "before the jobs": CLOUDFLARE_SECRETS, "after the jobs": CLOUDFLARE_SECRETS });
  });

  it("Secrets of Cloudflare under a key with the name of the job are refused", () => {
    const envAt = (indent: string): string =>
      [
        "env:",
        `${indent}  ${DEPLOY_JOB}: "\${{ secrets.CLOUDFLARE_API_TOKEN }}"`,
        `${indent}  ID: "\${{ secrets.CLOUDFLARE_ACCOUNT_ID }}"`,
      ].join("\n");
    const inAStep = workflowOf(jobStep("build", envAt(" ".repeat(8))));
    const build = workflowOf(jobStep("build", "if: always()"));
    const inTheWorkflow = `${envAt("")}\n${build}`;
    const outsideTheJobs = `defaults:\n${jobStep(DEPLOY_JOB, BOTH_SECRETS)}${build}`;

    expect({
      "in a step": secretReferences({ fileName: CI, text: inAStep }),
      "in the workflow": secretReferences({ fileName: CI, text: inTheWorkflow }),
      "above its own lines, outside the jobs": secretReferences({
        fileName: CI,
        text: outsideTheJobs,
      }),
    }).toEqual({
      "in a step": CLOUDFLARE_SECRETS,
      "in the workflow": CLOUDFLARE_SECRETS,
      "above its own lines, outside the jobs": CLOUDFLARE_SECRETS,
    });
  });

  it("Secrets of Cloudflare in another workflow are refused", () => {
    const text = workflowOf(jobStep(DEPLOY_JOB, BOTH_SECRETS));

    expect({
      "another name": secretReferences({ fileName: "release.yml", text }),
      "another extension": secretReferences({ fileName: "ci.yaml", text }),
    }).toEqual({ "another name": CLOUDFLARE_SECRETS, "another extension": CLOUDFLARE_SECRETS });
  });

  it("Any other secret in the job that deploys the guide is refused", () => {
    expect(unreportedIn(DEPLOY_JOB, FORBIDDEN_FORMS)).toEqual([]);
  });

  it("Secrets of Cloudflare written in another way are refused", () => {
    expect(unreportedIn(DEPLOY_JOB, LOOKALIKE_FORMS)).toEqual([]);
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
