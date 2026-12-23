// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { ERROR_KINDS } from "./error-kinds.ts";
import { placeOf, STACKS_BEGIN_WITH_THE_MESSAGE } from "./error-place.ts";
import type { ErrorReport } from "./ports/error-report-port.ts";

/** What is reported of what is not an error, or cannot be read. */
export const unknownErrorReport = (source: string): ErrorReport => ({
  name: "unknown",
  source,
  at: "unknown",
});

/** What is reported of an error: never its message, nor a name that is not that of a known kind. */
export const errorReportOf = (
  error: unknown,
  source: string,
  messageFirst: boolean = STACKS_BEGIN_WITH_THE_MESSAGE,
): ErrorReport => {
  if (!(error instanceof Error)) {
    return unknownErrorReport(source);
  }
  const { name } = error;
  return {
    name: ERROR_KINDS.has(name) ? name : "Error",
    source,
    at: placeOf(error, messageFirst),
  };
};

/**
 * The source of an error that Vue caught, from what Vue says of it: in production, a link that ends
 * in a code; in development, some words.
 */
export const vueSource = (info: string): string =>
  `vue-${info.replace(/.*#runtime-/, "").replaceAll(" ", "-")}`;
