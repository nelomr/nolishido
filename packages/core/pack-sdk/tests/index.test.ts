// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { PACKAGE_NAME } from "../src/index.ts";

test("exposes its package name", () => {
  expect(PACKAGE_NAME).toBe("@nolishido/pack-sdk");
});
