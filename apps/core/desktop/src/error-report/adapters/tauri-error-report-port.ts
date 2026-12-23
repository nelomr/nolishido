// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { invoke } from "@tauri-apps/api/core";

import type { ErrorReport, ErrorReportPort } from "../ports/error-report-port.ts";

function sendReport(report: ErrorReport): Promise<void> {
  return invoke<void>("report_ui_error", { report });
}

export function createTauriErrorReportPort(): ErrorReportPort {
  return { send: sendReport };
}
