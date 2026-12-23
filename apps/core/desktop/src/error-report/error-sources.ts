// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import type { App } from "vue";

import { errorReportOf, unknownErrorReport, vueSource } from "./error-report.ts";
import type { ErrorReport, ErrorReportPort } from "./ports/error-report-port.ts";

export type ReportError = (error: unknown, source: string) => void;

const readReport = (error: unknown, source: string): ErrorReport => {
  try {
    return errorReportOf(error, source);
  } catch {
    // An error can throw when it is read.
    return unknownErrorReport(source);
  }
};

const sendOrDrop = async (port: ErrorReportPort, report: ErrorReport): Promise<void> => {
  try {
    await port.send(report);
  } catch {
    // A refusal that nobody takes would be an unexpected error too, and be reported without end.
  }
};

/** Sends each different report once. One that cannot be sent is dropped. */
export const errorReporter = (port: ErrorReportPort): ReportError => {
  const reported = new Set<string>();
  return (error, source) => {
    const report = readReport(error, source);
    const identity = JSON.stringify([report.name, report.source, report.at]);
    if (reported.has(identity)) {
      return;
    }
    reported.add(identity);
    void sendOrDrop(port, report);
  };
};

/** Reports the errors that no code handles: those of the components and those of the page. */
export const watchUnexpectedErrors = (
  app: Pick<App, "config">,
  page: EventTarget,
  report: ReportError,
): void => {
  app.config.errorHandler = (error, _instance, info) => {
    // Once there is a handler, Vue does not write the error to the console.
    console.error(error);
    report(error, vueSource(info));
  };
  page.addEventListener("error", (event) => {
    // Browsers send some with no error in them, that no code threw.
    if (event instanceof ErrorEvent && event.error instanceof Error) {
      report(event.error, "window");
    }
  });
  page.addEventListener("unhandledrejection", (event) => {
    report("reason" in event ? event.reason : undefined, "promise");
  });
};

/** Reports a load that failed by an error of our own code, and not one that a command refused. */
export const reportFailedLoad =
  (report: ReportError) =>
  (error: unknown): void => {
    console.error(error);
    // What a command refuses is not an `Error`, and the command that refuses writes its cause.
    if (error instanceof Error) {
      report(error, "load");
    }
  };
