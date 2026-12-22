// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { effectScope } from "vue";

/** Runs a composable in a scope of its own, which ends when `remove` takes its component away. */
export const inComponent = <Made>(setup: () => Made): { made: Made; remove: () => void } => {
  const scope = effectScope();
  const made = scope.run(setup);
  if (made === undefined) {
    throw new Error("The composable gives nothing");
  }
  return { made, remove: () => scope.stop() };
};
