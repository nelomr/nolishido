// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { nextOrder } from "../src/blocks/table-order.ts";

test("Press on the name of a column", () => {
  expect(nextOrder(undefined, "title")).toEqual({ column: "title", direction: "ascending" });
});

test("Order that the rows have", () => {
  const ascending = { column: "title", direction: "ascending" } as const;

  expect([
    nextOrder(ascending, "title"),
    nextOrder(ascending, "author"),
    nextOrder({ column: "title", direction: "descending" }, "title"),
  ]).toEqual([
    { column: "title", direction: "descending" },
    { column: "author", direction: "ascending" },
    { column: "title", direction: "ascending" },
  ]);
});
