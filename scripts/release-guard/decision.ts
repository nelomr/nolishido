// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Pure release guard decision: no I/O, no clock, no `node:` import.
// The adapter `scripts/release-guard.ts` reads the binary; this module only decides.

/** The marker only the end-to-end test cfg compiles into an app binary. */
export const TEST_BUILD_MARKER = "nolishido-updater-e2e-test-build";

const ROOT_KEY_ID = /^[0-9a-f]{64}$/;

/** A `secrets` or `vars` context use, with the property name when it is a dot access. */
const CONTEXT_USE = /(?<![\w.-])(?:secrets|vars)\.?[\w-]*/gi;

const ALLOWED_ANYWHERE: readonly string[] = ["secrets.GITHUB_TOKEN"];

/** What the job that deploys the guide may name too. */
const ALLOWED_IN_GUIDE_DEPLOY: readonly string[] = [
  ...ALLOWED_ANYWHERE,
  "secrets.CLOUDFLARE_API_TOKEN",
  "secrets.CLOUDFLARE_ACCOUNT_ID",
];

const ascii = new TextEncoder();

/** Whether the ASCII bytes of `text` occur in `bytes`. */
const containsAscii = (bytes: Uint8Array, text: string): boolean => {
  const needle = ascii.encode(text);
  return bytes.some((_, start) => needle.every((byte, offset) => bytes[start + offset] === byte));
};

/** The outcome of the guard check on one binary: one reason per failed check. */
export interface GuardResult {
  readonly pass: boolean;
  readonly reasons: readonly string[];
}

/**
 * The root key id when `value` is exactly 64 lowercase hex characters, else `null`: an empty or short
 * id would match any binary.
 */
export const parseRootKeyId = (value: string): string | null =>
  ROOT_KEY_ID.test(value) ? value : null;

/**
 * Runs both checks on the binary's bytes, searching for the ASCII strings: it fails naming the test
 * marker when the marker is present, and fails naming the missing root key id when that id is absent.
 */
export const decideBinary = (binary: Uint8Array, rootKeyId: string): GuardResult => {
  const reasons = [
    ...(containsAscii(binary, TEST_BUILD_MARKER)
      ? [`the binary carries the test build marker ${TEST_BUILD_MARKER}`]
      : []),
    ...(containsAscii(binary, rootKeyId)
      ? []
      : [`the binary does not embed the root key id ${rootKeyId}`]),
  ];
  return { pass: reasons.length === 0, reasons };
};

/** A workflow: the name of its file in `.github/workflows`, and its text. */
export interface Workflow {
  readonly fileName: string;
  readonly text: string;
}

/**
 * Every `secrets` or `vars` context use in a workflow text (case-insensitive, not preceded by a word
 * character, `.` or `-`), inside or outside `${{ }}`, deny by default. `secrets.GITHUB_TOKEN` is allowed
 * anywhere, and the two secrets of Cloudflare only in the job `guide-deploy` of `ci.yml`. Any line with
 * an indent of two or less ends that job, a comment too, so what cannot be placed is refused.
 */
export const secretReferences = ({ fileName, text }: Workflow): string[] => {
  let topLevelLine: string | undefined;
  let jobLine: string | undefined;
  return text.split(/[\r\n]/).flatMap((line) => {
    if (/^\S/.test(line)) topLevelLine = line;
    if (/^\s{0,2}\S/.test(line)) jobLine = line;
    const inGuideDeploy =
      fileName === "ci.yml" && topLevelLine === "jobs:" && jobLine === "  guide-deploy:";
    const allowed = inGuideDeploy ? ALLOWED_IN_GUIDE_DEPLOY : ALLOWED_ANYWHERE;
    return Array.from(line.matchAll(CONTEXT_USE), ([use]) => use).filter(
      (use) => !allowed.includes(use),
    );
  });
};
