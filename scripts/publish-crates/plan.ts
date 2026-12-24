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

/** Publishable members that the index knows and whose version it does not list, in member order. */
export function cratesToPublish(members: readonly CrateMember[], index: CrateIndex): string[] {
  return members
    .filter(
      (member) => member.publishable && index.get(member.name)?.includes(member.version) === false,
    )
    .map((member) => member.name);
}

/** Publishable members that the index does not know (an absent key is not found), in member order. */
export function cratesWaiting(members: readonly CrateMember[], index: CrateIndex): string[] {
  return members
    .filter((member) => member.publishable && !index.has(member.name))
    .map((member) => member.name);
}
