// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { FrameTexts } from "@nolishido/ui";

const frame: FrameTexts = {
  navigation: "Main",
  toggleSidebar: "Toggle sidebar",
  skipToContent: "Skip to content",
};

/** The English texts of the neutral shell. */
export const SHELL_TEXTS = {
  brandName: "Nolishido Core",
  frame,
  systemGroup: "System",
  about: {
    title: "About",
    product: "Product",
    version: "Version",
    identifier: "Identifier",
    unavailable: "App information is unavailable.",
  },
} as const;
