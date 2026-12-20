// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The `--<name> <value>` options of an updater end-to-end helper, every one required.
import { parseArgs } from "node:util";

/**
 * The reader of the command line's `--<name> <value>` options for `names`; throws on an unknown
 * option, and on a name that is missing from the command line.
 */
export function requiredOptions(names: readonly string[]): (name: string) => string {
  const options = Object.fromEntries(names.map((name) => [name, { type: "string" as const }]));
  const { values } = parseArgs({ options, strict: true });
  return (name: string): string => {
    const value = values[name];
    if (typeof value !== "string") {
      throw new Error(`--${name} <value> is required`);
    }
    return value;
  };
}
