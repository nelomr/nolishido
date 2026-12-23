// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** The wording of the About screen. */
export interface AboutTexts {
  readonly title: string;
  readonly product: string;
  readonly version: string;
  readonly identifier: string;
  readonly unavailable: string;
}

/** The English texts of the About screen. */
export const ABOUT_TEXTS: AboutTexts = {
  title: "About",
  product: "Product",
  version: "Version",
  identifier: "Identifier",
  unavailable: "App information is unavailable.",
};
