// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { AppButton } from "../src/index.ts";
import { elementsByTag, nameOfButton, readMarkup, rendered, textOf } from "./rendered-markup.ts";

const drawnButtons = async (props: Record<string, unknown>) => {
  const root = readMarkup(await rendered(AppButton, props));
  return elementsByTag(root, "button").map((button) => ({
    type: button.attributes.get("type"),
    disabled: button.attributes.has("disabled"),
    name: nameOfButton(root, button),
    shows: textOf(button),
  }));
};

test("Button beside a form", async () => {
  const buttons = await drawnButtons({ label: "Save" });

  expect(buttons.map(({ type, name, shows }) => ({ type, name, shows }))).toEqual([
    { type: "button", name: "Save", shows: "Save" },
  ]);
});

test("Icon in a button", async () => {
  const buttons = await drawnButtons({ label: "Save", icon: "info" });

  expect(buttons.map(({ name }) => name)).toEqual(["Save"]);
});

test("Disabled button", async () => {
  const buttons = await drawnButtons({ label: "Save", disabled: true });

  expect(buttons.map(({ disabled }) => disabled)).toEqual([true]);
});
