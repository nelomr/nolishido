// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Crates to publish: pure decision over cargo members and the registry index.

export type CrateMember = {
  readonly name: string;
  readonly version: string;
  readonly publishable: boolean;
};

export type CrateIndex = ReadonlyMap<string, readonly string[]>;

/** Publishable members whose version the index does not list (an absent key is not found), in member order. */
export function cratesToPublish(members: readonly CrateMember[], index: CrateIndex): string[] {
  return members
    .filter(
      (member) => member.publishable && index.get(member.name)?.includes(member.version) !== true,
    )
    .map((member) => member.name);
}
