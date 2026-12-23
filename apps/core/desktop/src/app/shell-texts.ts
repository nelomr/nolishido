// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { FrameTexts, LoadTexts } from "@nolishido/ui";

import { ABOUT_TEXTS } from "../features/about/components/about-texts.ts";

const frame: FrameTexts = {
  navigation: "Main",
  toggleSidebar: "Toggle sidebar",
  skipToContent: "Skip to content",
};

const load: LoadTexts = { loading: "Loading…", retry: "Try again" };

/** The English texts of the neutral shell. */
export const SHELL_TEXTS = {
  brandName: "Nolishido Core",
  frame,
  systemGroup: "System",
  load,
  about: ABOUT_TEXTS,
} as const;
