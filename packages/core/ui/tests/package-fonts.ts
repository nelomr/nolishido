// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/**
 * Until the fonts of the package are in the page, so that a text is measured in its own letters. An
 * engine can begin to load a font only once a text needs it, and say before that that all are ready.
 */
export const loadPackageFonts = async (): Promise<void> => {
  await Promise.all([...document.fonts].map((font) => font.load()));
};
