// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { readFileSync } from "node:fs";

import { describe, expect, it } from "vite-plus/test";

import { RELEASE_FILE_TABLE } from "../release-only/release-files.ts";
import { readKnopeVersionedFiles } from "./knope-versioned-files.ts";

const KNOPE_TOML = new URL("../../knope.toml", import.meta.url);

describe("Release-file table", () => {
  it("The release-file table lists exactly the knope versioned files", () => {
    const knope = readKnopeVersionedFiles(readFileSync(KNOPE_TOML, "utf8"));

    expect([...knope.plainPaths].sort()).toEqual(
      [...RELEASE_FILE_TABLE.packageJsons, "Cargo.toml"].sort(),
    );
    expect([...knope.cargoLockDependencies].sort()).toEqual(
      [...RELEASE_FILE_TABLE.cargoLockEntries].sort(),
    );
    expect([...knope.cargoTomlDependencies].sort()).toEqual(
      [...RELEASE_FILE_TABLE.workspaceDependencies].sort(),
    );
  });
});
