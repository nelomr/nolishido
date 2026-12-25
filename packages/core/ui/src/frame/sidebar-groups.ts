// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { IconName } from "../atoms/icon-shapes.ts";

/** A screen of the app, as the sidebar lists it. */
export interface SidebarItem {
  /** Tells the item apart; it is what `current` names. */
  readonly id: string;
  /** The name of the screen. */
  readonly label: string;
  /** The icon beside the name, and alone when the sidebar is collapsed. */
  readonly icon: IconName;
  /** The address of the screen, within the page. */
  readonly href: `#${string}`;
}

/** Screens that go together, under one title. */
export interface SidebarGroup {
  /** Tells the group apart. */
  readonly id: string;
  /** The name of the group. */
  readonly label: string;
  /** The screens of the group, in order. */
  readonly items: readonly SidebarItem[];
}

/** The texts of the frame, which the app gives. */
export interface FrameTexts {
  /** The name of the sidebar for assistive technology. */
  readonly navigation: string;
  /** The name of the button that collapses and opens the sidebar. */
  readonly toggleSidebar: string;
  /** The link that goes past the sidebar to the content. */
  readonly skipToContent: string;
}
