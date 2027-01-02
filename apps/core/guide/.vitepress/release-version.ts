// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** Three numbers and nothing else, so that no part of it can be read as markup. */
const VERSION = /^\d+\.\d+\.\d+$/;

/** The version in the text of a `package.json`, which the guide writes as it is. */
export const releaseVersion = (manifest: string): string => {
  const read: unknown = JSON.parse(manifest);
  const version =
    typeof read === "object" && read !== null && "version" in read ? read.version : undefined;
  if (typeof version !== "string" || !VERSION.test(version)) {
    throw new Error(`package.json has no version number: ${JSON.stringify(version)}`);
  }
  return version;
};
