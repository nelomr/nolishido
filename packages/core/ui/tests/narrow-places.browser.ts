// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Parts in a place narrower than what they hold.
import { expect, test } from "vite-plus/test";
import { page } from "vite-plus/test/browser";
import { h } from "vue";

import { FieldRow, TextInput } from "../src/index.ts";
import { every, inPage, linesOf, one, usePage } from "./in-page.ts";

usePage();

test("Narrow row", async () => {
  await page.viewport(800, 600);
  await inPage(() => h("dl", h(FieldRow, { label: "Copies", value: "Three" })), {
    width: "350px",
  });

  const label = one("dt", HTMLElement).getBoundingClientRect();
  const value = one("dd", HTMLElement).getBoundingClientRect();

  expect({
    under: value.top >= label.bottom,
    sidesApart: value.left - label.left,
    width: value.width,
  }).toEqual({ under: true, sidesApart: 0, width: 350 });
});

test("Unit longer than its place", async () => {
  await page.viewport(800, 600);
  const host = await inPage(
    () =>
      ["kg", "k".repeat(60)].map((unit) =>
        h(TextInput, { modelValue: "12", label: "Weight", unit }),
      ),
    { width: "200px" },
  );
  const column = host.getBoundingClientRect();

  const seen = every("input", host).map((field) => {
    // What describes the field begins with its unit.
    const described = field.getAttribute("aria-describedby")?.split(" ")[0] ?? "";
    const unit = one(`#${CSS.escape(described)}`, HTMLElement, host);
    const fieldBox = field.getBoundingClientRect();
    const unitBox = unit.getBoundingClientRect();
    return {
      beside:
        unitBox.left >= fieldBox.right &&
        unitBox.top < fieldBox.bottom + unitBox.height &&
        unitBox.bottom > fieldBox.top - unitBox.height,
      whole: unit.scrollWidth <= unit.clientWidth && unitBox.right <= column.right + 0.5,
      lines: linesOf(unit) > 1 ? "several" : "one",
      fieldWider: fieldBox.width > unitBox.width,
    };
  });

  const each = { beside: true, whole: true, fieldWider: true };
  expect(seen).toEqual([
    { ...each, lines: "one" },
    { ...each, lines: "several" },
  ]);
});
