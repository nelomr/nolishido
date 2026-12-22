// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { IconName } from "../atoms/icon-shapes.ts";

export interface SidebarItem {
  readonly id: string;
  readonly label: string;
  readonly icon: IconName;
  readonly href: `#${string}`;
}

export interface SidebarGroup {
  readonly id: string;
  readonly label: string;
  readonly items: readonly SidebarItem[];
}

export interface FrameTexts {
  readonly navigation: string;
  readonly toggleSidebar: string;
  readonly skipToContent: string;
}
