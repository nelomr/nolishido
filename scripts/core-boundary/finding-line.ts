// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { Finding } from "./scan.ts";

/** `<path>[:<line>] <rule>[ <term>][ <expected>]`; a `denylisted-name` finding carries no term. */
export const findingLine = (finding: Finding): string => {
  const line = finding.line === undefined ? "" : `:${finding.line}`;
  const term = finding.term === undefined ? "" : ` ${finding.term}`;
  const expected = finding.expected === undefined ? "" : ` ${finding.expected}`;
  return `${finding.path}${line} ${finding.rule}${term}${expected}\n`;
};
