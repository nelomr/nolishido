// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// What the runner of the tests in a page decides with no I/O: where to look for the browser, and
// where the address of the tests is in what Vitest prints.

const USUAL_PLACES: Partial<Record<NodeJS.Platform, readonly string[]>> = {
  darwin: [
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/Applications/Chromium.app/Contents/MacOS/Chromium",
  ],
  linux: ["/usr/bin/google-chrome", "/usr/bin/google-chrome-stable", "/usr/bin/chromium"],
};

/** A browser that is named is the only one looked for: another one would hide the mistake. */
export const chromePlaces = (
  named: string | undefined,
  platform: NodeJS.Platform,
): readonly string[] =>
  named !== undefined && named !== "" ? [named] : (USUAL_PLACES[platform] ?? []);

/** The address of the page of the tests, once the line that has it is whole. */
export const testsAddressIn = (output: string): string | undefined =>
  /(https?:\/\/[^\s/]+\/__vitest_test__\/\S*)\s/.exec(output)?.[1];
