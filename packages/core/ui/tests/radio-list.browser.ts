// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";
import { userEvent } from "vite-plus/test/browser";
import { h, nextTick } from "vue";

import { RadioList } from "../src/index.ts";
import { every, inPage, nth, usePage } from "./in-page.ts";

usePage();

test("Radio that the app refuses", async () => {
  const told: string[] = [];
  const options = [
    { id: "atlas", label: "Atlas" },
    { id: "maps", label: "Maps" },
  ];
  // The app keeps its choice, whatever it is told.
  await inPage(() =>
    h(RadioList, {
      modelValue: "atlas",
      legend: "Pick one",
      groups: [{ options }],
      "onUpdate:modelValue": (id: string) => told.push(id),
    }),
  );
  const pressRefused = async (): Promise<boolean[]> => {
    await userEvent.click(nth("label", 1));
    await nextTick();
    return every("input").map((radio) => radio.matches(":checked"));
  };

  const first = await pressRefused();
  const again = await pressRefused();

  expect({ first, again, told }).toEqual({
    first: [true, false],
    again: [true, false],
    told: ["maps", "maps"],
  });
});
