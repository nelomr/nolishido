// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";
import { h } from "vue";

import { AppButton } from "../src/index.ts";
import { appStyleFirst, every, inPage, usePage } from "./in-page.ts";

usePage();

test("Plain class over a part", async () => {
  appStyleFirst(".library-rounded { border-radius: 20px; }");

  const host = await inPage(() => [
    h(AppButton, { label: "Borrow", class: "library-rounded" }),
    h(AppButton, { label: "Return" }),
  ]);

  const ofThePackage = getComputedStyle(document.documentElement)
    .getPropertyValue("--radius-control")
    .trim();
  expect(every("button", host).map((button) => getComputedStyle(button).borderRadius)).toEqual([
    "20px",
    ofThePackage,
  ]);
});
