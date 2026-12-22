// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import { useGroupFolds } from "../src/frame/group-folds.ts";
import { inComponent } from "./component-scope.ts";

test("Folded group in a collapsed sidebar", () => {
  const folds = inComponent(() => useGroupFolds()).made;
  // A browser reports `open` when it draws a group open, and after each change of it, late.
  folds.report("system", true, false);
  folds.report("system", false, false);

  const whileCollapsed = folds.isOpen("system", true);
  folds.report("system", true, true);
  const onExpand = folds.isOpen("system", false);
  folds.report("system", false, false);
  const afterTheReport = folds.isOpen("system", false);

  expect({ whileCollapsed, onExpand, afterTheReport }).toEqual({
    whileCollapsed: true,
    onExpand: false,
    afterTheReport: false,
  });
});
