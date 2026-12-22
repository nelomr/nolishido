// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The two fonts as their authors publish them: where each comes from, and the SHA-256 of the font file
// and of the `OFL.txt` of its repository.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";

export const RECORDED_FONTS = [
  {
    family: "Atkinson Hyperlegible Mono",
    repository: "googlefonts/atkinson-hyperlegible-next-mono",
    commit: "154d503",
    originalPath: "fonts/webfonts/AtkinsonHyperlegibleMono[wght].woff2",
    sha256: "4cf41c5cacdb2e98311929f3a482e95b2299ca34e6f389e8968a9075e355d58a",
    oflSha256: "1ebb31cf7393164f20d10c1d48406cddb5314feff8465531cf1e4ba37e9dd740",
  },
  {
    family: "Atkinson Hyperlegible Next",
    repository: "googlefonts/atkinson-hyperlegible-next",
    commit: "7925f50",
    originalPath: "fonts/webfonts/AtkinsonHyperlegibleNext[wght].woff2",
    sha256: "abde1ad5cf78b9ac575ef90d991f2e9101eb0b3b6668bde9a00e2e1e27d99afd",
    oflSha256: "aca6a428580965d2297d1b718042dd427c2a9443ece3b0d02d758e161e0c4030",
  },
] as const;

export const fileSha256 = (path: string): string =>
  createHash("sha256").update(readFileSync(path)).digest("hex");
