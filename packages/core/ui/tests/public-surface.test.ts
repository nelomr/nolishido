// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { expect, test } from "vite-plus/test";

import * as packageExports from "../src/index.ts";

test("What the package exports", () => {
  expect(Object.keys(packageExports).toSorted()).toEqual([
    "AppButton",
    "AppFrame",
    "AppIcon",
    "AppNotice",
    "FieldGrid",
    "FieldRow",
    "FieldsBlock",
    "LoadNotice",
    "NamedValue",
    "PageFoot",
    "RadioList",
    "ScreenHeader",
    "SelectField",
    "StatusBadge",
    "TableBlock",
    "TextArea",
    "TextBlock",
    "TextInput",
  ]);
});
