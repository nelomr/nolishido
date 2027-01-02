// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { placeHint } from "../src/atoms/hint-place.ts";

/** A field of 24 px, this far from the top of a window of 640, with this room beside its button. */
const at = (top: number, wanted: number, free = 0) => ({
  top,
  bottom: top + 24,
  windowHeight: 640,
  wanted,
  free,
  width: 480,
});

/** The side that is taken, and whether what is given to the help is some of the room of that side. */
const placed = (top: number, wanted: number) => {
  const { side, room } = placeHint(at(top, wanted));
  const most = side === "under" ? 640 - top - 24 : top;
  return { side, room: room > 0 && room <= most };
};

test("Help beside its button when there is room beside it", () => {
  expect(placeHint(at(200, 100, 520)).side).toBe("beside");
});

test("Help under the field where it fits, also with more room over it", () => {
  expect(placed(400, 100)).toEqual({ side: "under", room: true });
});

test("Help under the field when it does not fit over it and there is more room there", () => {
  expect(placed(40, 100)).toEqual({ side: "under", room: true });
});

test("Help over the field when there is none under it", () => {
  expect(placed(500, 200)).toEqual({ side: "over", room: true });
});

test("Help over the field when it fits on neither side and there is more room over it", () => {
  expect(placed(500, 900)).toEqual({ side: "over", room: true });
});
