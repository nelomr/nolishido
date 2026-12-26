// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** The wording of the About screen. */
export interface AboutTexts {
  readonly title: string;
  readonly version: string;
  readonly unavailable: string;
}

/** The English texts of the About screen. */
export const ABOUT_TEXTS: AboutTexts = {
  title: "About",
  version: "Version",
  unavailable: "The version could not be read.",
};
