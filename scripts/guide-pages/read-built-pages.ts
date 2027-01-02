// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// What the check of the built guide reads from disk.
import { existsSync } from "node:fs";
import { readdir, readFile } from "node:fs/promises";
import { join, relative, sep } from "node:path";

import type { BuiltFile } from "../../apps/core/guide/page-check/find-faults.ts";

/** Every page, style sheet and text file of the built folder, with `/` in its path on every system. */
export const readBuiltPages = async (outDir: string): Promise<readonly BuiltFile[]> => {
  const entries = await readdir(outDir, { recursive: true, withFileTypes: true });
  const files = entries.filter((entry) => entry.isFile() && /\.(?:html|css|txt)$/.test(entry.name));
  return Promise.all(
    files.map(async (entry) => {
      const file = join(entry.parentPath, entry.name);
      const path = relative(outDir, file).split(sep).join("/");
      return { path, text: await readFile(file, "utf8") };
    }),
  );
};

/** Fails with no file: a guide with no headers has no policy to be checked against. */
export const readHeadersFile = (outDir: string): Promise<string> =>
  readFile(join(outDir, "_headers"), "utf8");

/** A path that climbs is never a file of the tree, whatever it would reach. */
export const hasFileIn =
  (tree: string) =>
  (path: string): boolean =>
    !path.split("/").includes("..") && existsSync(join(tree, path));
