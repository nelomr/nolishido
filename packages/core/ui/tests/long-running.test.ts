// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { afterEach, expect, test, vi } from "vite-plus/test";
import { nextTick, ref } from "vue";

import { LoadNotice } from "../src/index.ts";
import { LOADING_TEXT_DELAY_MS, useLongRunning } from "../src/molecules/long-running.ts";
import { inComponent } from "./component-scope.ts";
import { readMarkup, rendered, textsOfRole } from "./rendered-markup.ts";

/** A load that runs from now, watched as its notice watches it. */
const runningLoad = () => {
  const running = ref(true);
  const { made: long, remove } = inComponent(() => useLongRunning(running, LOADING_TEXT_DELAY_MS));
  const change = async (value: boolean): Promise<void> => {
    running.value = value;
    await nextTick();
  };
  return { long, change, remove };
};

/** What the notice of a load says as soon as it is drawn. */
const drawnAtOnce = async () => {
  const texts = { loading: "Loading…", retry: "Try again" };
  const props = { loading: true, failed: false, message: "It failed.", texts };
  const root = readMarkup(await rendered(LoadNotice, props));
  return { status: textsOfRole(root, "status"), alert: textsOfRole(root, "alert") };
};

afterEach(() => {
  vi.useRealTimers();
});

test("Short load", async () => {
  const atOnce = await drawnAtOnce();
  vi.useFakeTimers();

  const ended = runningLoad();
  vi.advanceTimersByTime(499);
  await ended.change(false);
  vi.advanceTimersByTime(500);

  const gone = runningLoad();
  vi.advanceTimersByTime(499);
  gone.remove();
  vi.advanceTimersByTime(500);

  const kept = runningLoad();
  vi.advanceTimersByTime(499);
  const at499 = kept.long.value;
  vi.advanceTimersByTime(1);
  const at500 = kept.long.value;

  // The load that follows a long one is short until it has run as long.
  await kept.change(false);
  await kept.change(true);
  vi.advanceTimersByTime(499);

  expect({
    atOnce,
    ended: ended.long.value,
    gone: gone.long.value,
    kept: [at499, at500],
    next: kept.long.value,
  }).toEqual({
    atOnce: { status: [""], alert: [""] },
    ended: false,
    gone: false,
    kept: [false, true],
    next: false,
  });
});
