// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { releaseVersion } from "../.vitepress/release-version.ts";

test("The guide is not built without a version number", () => {
  const manifests = [
    "{}",
    '{"version": ""}',
    '{"version": 6}',
    '{"version": "0.6"}',
    '{"version": "v0.6.3"}',
    '{"version": "0.6.3<b>"}',
  ];

  for (const manifest of manifests) {
    expect(() => releaseVersion(manifest)).toThrow("no version number");
  }
  expect(releaseVersion('{"version": "0.6.3"}')).toBe("0.6.3");
});
