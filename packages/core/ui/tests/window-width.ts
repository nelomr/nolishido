// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { vi } from "vite-plus/test";

class WidthAnswer extends EventTarget {
  matches = false;
}

/**
 * A window of the width the test gives it. Its global `matchMedia` answers `(width < Npx)` as a
 * browser does, tells each listener when that answer changes, and records what it was asked.
 */
export const openWindow = (width: number): { asked: string[]; resize: (to: number) => void } => {
  const asked: string[] = [];
  const answers: { answer: WidthAnswer; limit: number }[] = [];
  let current = width;

  vi.stubGlobal("matchMedia", (media: string) => {
    const answer = new WidthAnswer();
    const limit = Number(/\d+/.exec(media)?.[0]);
    answer.matches = current < limit;
    asked.push(media);
    answers.push({ answer, limit });
    return answer;
  });

  const resize = (to: number): void => {
    current = to;
    for (const { answer, limit } of answers) {
      if (answer.matches !== to < limit) {
        answer.matches = to < limit;
        answer.dispatchEvent(new Event("change"));
      }
    }
  };

  return { asked, resize };
};
