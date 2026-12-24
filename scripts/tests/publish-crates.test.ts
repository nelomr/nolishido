// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { describe, expect, it } from "vite-plus/test";

import {
  type CrateIndex,
  type CrateMember,
  cratesToPublish,
  cratesWaiting,
} from "../publish-crates/plan.ts";

const publishable = (name: string, version: string): CrateMember => ({
  name,
  version,
  publishable: true,
});

describe("Crates that the release publishes", () => {
  it("Unpublished crate is selected", () => {
    const members = [publishable("crate-a", "0.2.0")];
    const index: CrateIndex = new Map([["crate-a", ["0.1.0"]]]);

    expect(cratesToPublish(members, index)).toEqual(["crate-a"]);
  });

  it("Already published crate is skipped", () => {
    const members = [publishable("crate-a", "0.2.0")];
    const index: CrateIndex = new Map([["crate-a", ["0.2.0"]]]);

    expect(cratesToPublish(members, index)).toEqual([]);
  });

  it("Unpublishable crate is never selected", () => {
    const members: CrateMember[] = [{ name: "crate-c", version: "0.1.0", publishable: false }];
    const index: CrateIndex = new Map();

    expect(cratesToPublish(members, index)).not.toContain("crate-c");
    expect(cratesWaiting(members, index)).not.toContain("crate-c");
  });

  it("Crate that the index does not know waits for its publication by hand", () => {
    const members = [publishable("crate-b", "0.1.0"), publishable("crate-a", "0.2.0")];
    const index: CrateIndex = new Map([["crate-a", ["0.1.0"]]]);

    expect(cratesToPublish(members, index)).toEqual(["crate-a"]);
    expect(cratesWaiting(members, index)).toEqual(["crate-b"]);
  });
});
