// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Thin adapter of the release guard check: reads the app binary, lets `./release-guard/decision.ts`
// decide, then prints one stderr line per reason. Exit 0 when it passes, 1 when refused, 2 on a usage or
// read error (fail closed).
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";

import { decideBinary, parseRootKeyId } from "./release-guard/decision.ts";

const USAGE = "usage: release-guard --binary <path> --root-key-id <64 lowercase hex>";

interface GuardArgs {
  readonly binary: string;
  readonly rootKeyId: string;
}

const guardArgs = (): GuardArgs => {
  const { values } = parseArgs({
    options: { binary: { type: "string" }, "root-key-id": { type: "string" } },
    strict: true,
  });
  const rootKeyId = parseRootKeyId(values["root-key-id"] ?? "");
  if (values.binary === undefined || rootKeyId === null) throw new Error(USAGE);
  return { binary: values.binary, rootKeyId };
};

try {
  const { binary, rootKeyId } = guardArgs();
  const result = decideBinary(readFileSync(binary), rootKeyId);
  for (const reason of result.reasons) process.stderr.write(`${reason}\n`);
  process.exitCode = result.pass ? 0 : 1;
} catch (error) {
  process.stderr.write(`release-guard: ${error instanceof Error ? error.message : "error"}\n`);
  process.exitCode = 2;
}
