// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The runner of the tests in a page, on a computer whose browser is not where it is said to be.
import { spawnSync } from "node:child_process";
import { mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { expect, test } from "vite-plus/test";

const script = fileURLToPath(new URL("../page-tests.ts", import.meta.url));

test("Browser that does not start", () => {
  const temporary = mkdtempSync(join(tmpdir(), "page-tests-check-"));
  const missing = join(temporary, "no-browser");

  // It returns only once nothing holds its output, so nothing that it started is left.
  const run = spawnSync(process.execPath, [script], {
    encoding: "utf8",
    env: { ...process.env, CHROME_PATH: missing, TMPDIR: temporary },
    timeout: 30_000,
  });
  const left = readdirSync(temporary);
  rmSync(temporary, { recursive: true, force: true });

  expect({ status: run.status, named: run.stderr.includes(missing), left }).toEqual({
    status: 1,
    named: true,
    left: [],
  });
});
