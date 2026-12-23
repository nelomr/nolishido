// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The unexpected errors of the window, from where they are caught to what the shell is told of them.
import process from "node:process";

import { useQuery } from "@pinia/colada";
import { invoke } from "@tauri-apps/api/core";
import { mockIPC } from "@tauri-apps/api/mocks";
import { afterEach, beforeEach, expect, test, vi } from "vite-plus/test";
import type * as Vue from "vue";
import { createSSRApp } from "vue";
import { renderToString } from "vue/server-renderer";

import { inComponent } from "../../../../packages/core/ui/tests/component-scope.ts";
import { mountApp } from "../src/app/mount-app.ts";
import { errorReportOf, vueSource } from "../src/error-report/error-report.ts";
import {
  errorReporter,
  reportFailedLoad,
  watchUnexpectedErrors,
} from "../src/error-report/error-sources.ts";
import type { ErrorReport, ErrorReportPort } from "../src/error-report/ports/error-report-port.ts";

// There is no document to draw in: the app that starts here is the real one, but for its drawing.
vi.mock("vue", async (importOriginal) => {
  const vue = await importOriginal<typeof Vue>();
  const createApp: typeof vue.createApp = (...args) =>
    Object.assign(vue.createApp(...args), { mount: () => ({}) });
  return { ...vue, createApp };
});

const WORDS = "cannot read http://tauri.localhost/assets/words-of-the-user.js:7:7";

/** An error with the stack that V8, the engine of these tests, writes for it in a built app. */
const thrownAt = (error: Error, place: string): Error =>
  Object.assign(error, {
    stack: `${error.name}: ${error.message}\n    at read (http://tauri.localhost/assets/${place})`,
  });

/** An event of a promise that nobody waits for; Node has no class for it. */
const unhandledRejection = (reason: unknown): Event =>
  Object.assign(new Event("unhandledrejection"), { reason });

const settled = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

const keepingPort = (): { port: ErrorReportPort; reports: ErrorReport[] } => {
  const reports: ErrorReport[] = [];
  const send = (report: ErrorReport): Promise<void> => {
    reports.push(report);
    return Promise.resolve();
  };
  return { port: { send }, reports };
};

/** The commands that the page calls, with what it gives them. A command called `refused` is refused. */
const calledCommands = (): { command: string; given: unknown }[] => {
  const calls: { command: string; given: unknown }[] = [];
  mockIPC((command, given) => {
    calls.push({ command, given });
    return command === "refused" ? Promise.reject("the shell refuses it") : null;
  });
  return calls;
};

/** The app, started in a page that has a place for it. */
const startedApp = (): Vue.App => {
  const findRoot = vi.fn<() => HTMLElement>();
  vi.mocked(findRoot, { partial: true }).mockReturnValue({ id: "app" });
  return mountApp(findRoot());
};

const consoleError = vi.spyOn(console, "error");

beforeEach(() => {
  consoleError.mockReset();
  vi.stubGlobal("window", new EventTarget());
});

afterEach(() => {
  vi.unstubAllGlobals();
});

test("Error while the app starts", () => {
  const calls = calledCommands();
  const start = (): void => {
    try {
      mountApp(null);
    } catch (error) {
      // As a browser does with an error that no code catches.
      window.dispatchEvent(new ErrorEvent("error", { error }));
      throw error;
    }
  };

  expect(start).toThrow("The page has no #app element");
  expect(calls).toEqual([
    {
      command: "report_ui_error",
      given: { report: { name: "Error", source: "window", at: "unknown" } },
    },
  ]);
});

test("Error in a component of the app that started", () => {
  const calls = calledCommands();
  const app = startedApp();

  const error = thrownAt(new TypeError(WORDS), "index-BX3kQ1.js:1:101");
  app.config.errorHandler?.(error, null, "render function");

  expect(calls).toEqual([
    {
      command: "report_ui_error",
      given: {
        report: { name: "TypeError", source: "vue-render-function", at: "index-BX3kQ1.js:1:101" },
      },
    },
  ]);
});

test("Load that fails", async () => {
  const calls = calledCommands();
  const broken = thrownAt(new TypeError(WORDS), "index-BX3kQ1.js:1:404");
  const app = startedApp();

  const { made } = app.runWithContext(() =>
    inComponent(() => ({
      refused: useQuery({ key: ["refused"], query: () => invoke("refused") }),
      broken: useQuery({ key: ["broken"], query: () => Promise.reject(broken) }),
    })),
  );
  await settled();

  expect([made.refused.status.value, made.broken.status.value]).toEqual(["error", "error"]);
  expect(calls.filter(({ command }) => command !== "refused")).toEqual([
    {
      command: "report_ui_error",
      given: { report: { name: "TypeError", source: "load", at: "index-BX3kQ1.js:1:404" } },
    },
  ]);
  expect(consoleError.mock.calls).toContainEqual([broken]);
});

test("Error that no code handles", async () => {
  const { port, reports } = keepingPort();
  const page = new EventTarget();
  const whileDrawing = thrownAt(new TypeError(WORDS), "index-BX3kQ1.js:1:101");
  const app = createSSRApp({
    render: () => {
      throw whileDrawing;
    },
  });
  watchUnexpectedErrors(app, page, errorReporter(port));

  // Vue throws again, here, an error that the app does not take.
  await renderToString(app).catch(() => "");
  const inListener = thrownAt(new RangeError(WORDS), "index-BX3kQ1.js:1:202");
  page.dispatchEvent(new ErrorEvent("error", { error: inListener, message: WORDS }));
  page.dispatchEvent(unhandledRejection(thrownAt(new SyntaxError(WORDS), "index-BX3kQ1.js:1:303")));
  page.dispatchEvent(unhandledRejection(WORDS));

  expect(reports).toEqual([
    { name: "TypeError", source: "vue-render-function", at: "index-BX3kQ1.js:1:101" },
    { name: "RangeError", source: "window", at: "index-BX3kQ1.js:1:202" },
    { name: "SyntaxError", source: "promise", at: "index-BX3kQ1.js:1:303" },
    // A promise that ends with a text, which has no kind and no place.
    { name: "unknown", source: "promise", at: "unknown" },
  ]);
  expect(consoleError.mock.calls).toEqual([[whileDrawing]]);
});

test("Error event with no error in it", () => {
  const { port, reports } = keepingPort();
  const page = new EventTarget();
  watchUnexpectedErrors(createSSRApp({}), page, errorReporter(port));

  const message = "ResizeObserver loop completed with undelivered notifications.";
  page.dispatchEvent(new ErrorEvent("error", { message }));
  page.dispatchEvent(new ErrorEvent("error", { message: WORDS, error: WORDS }));

  expect(reports).toEqual([]);
});

test("Message stays out of the report", () => {
  const inV8 = thrownAt(new TypeError(WORDS), "index-BX3kQ1.js:1:20431");
  const inWebKit = Object.assign(new TypeError(WORDS), {
    stack: "@tauri://localhost/assets/index-CZy7PlGY.js:1:93327",
  });

  expect({
    inV8: errorReportOf(inV8, "vue-1", true),
    inWebKit: errorReportOf(inWebKit, "vue-1", false),
    // Its real stack begins with the message, and no frame of it is in a built app.
    inThisEngine: errorReportOf(new TypeError(WORDS), "window"),
    textThatWasThrown: errorReportOf(WORDS, "promise"),
    objectThatWasThrown: errorReportOf({ name: WORDS, message: WORDS, stack: WORDS }, "promise"),
  }).toEqual({
    inV8: { name: "TypeError", source: "vue-1", at: "index-BX3kQ1.js:1:20431" },
    inWebKit: { name: "TypeError", source: "vue-1", at: "index-CZy7PlGY.js:1:93327" },
    inThisEngine: { name: "TypeError", source: "window", at: "unknown" },
    textThatWasThrown: { name: "unknown", source: "promise", at: "unknown" },
    objectThatWasThrown: { name: "unknown", source: "promise", at: "unknown" },
  });
});

test("Error with a kind of its own", () => {
  const named = Object.assign(new Error(WORDS), { name: "Maria.Lopez" });

  expect({
    fromAnAnswer: errorReportOf(named, "load").name,
    ofTheLanguage: errorReportOf(new TypeError(WORDS), "load").name,
    ofTheBrowser: errorReportOf(new DOMException(WORDS, "AbortError"), "load").name,
  }).toEqual({ fromAnAnswer: "Error", ofTheLanguage: "TypeError", ofTheBrowser: "AbortError" });
});

test("Error that cannot be read", () => {
  const { port, reports } = keepingPort();
  const report = errorReporter(port);
  const unreadable = Object.defineProperty(new TypeError(WORDS), "stack", {
    get: () => {
      throw new Error(WORDS);
    },
  });

  expect(() => report(unreadable, "window")).not.toThrow();
  expect(reports).toEqual([{ name: "unknown", source: "window", at: "unknown" }]);
});

test("Error whose name is not a text", () => {
  const { port, reports } = keepingPort();
  const error = thrownAt(new TypeError(WORDS), "index-BX3kQ1.js:1:505");

  errorReporter(port)(Object.assign(error, { name: 7 }), "window");

  expect(reports).toEqual([{ name: "Error", source: "window", at: "index-BX3kQ1.js:1:505" }]);
});

test("Error that repeats", () => {
  const { port, reports } = keepingPort();
  const failLoad = reportFailedLoad(errorReporter(port));

  // Three times, then another one, and the first one again: it is still the same run.
  for (const column of [606, 606, 606, 707, 606]) {
    failLoad(thrownAt(new TypeError(WORDS), `index-BX3kQ1.js:1:${column}`));
  }

  expect(reports).toEqual([
    { name: "TypeError", source: "load", at: "index-BX3kQ1.js:1:606" },
    { name: "TypeError", source: "load", at: "index-BX3kQ1.js:1:707" },
  ]);
});

test.each([
  { build: "production", info: "https://vuejs.org/error-reference/#runtime-1", source: "vue-1" },
  { build: "production", info: "https://vuejs.org/error-reference/#runtime-sp", source: "vue-sp" },
  { build: "development", info: "render function", source: "vue-render-function" },
  { build: "development", info: "component event handler", source: "vue-component-event-handler" },
])("Source of an error that Vue caught in $build: $source", ({ info, source }) => {
  expect(vueSource(info)).toBe(source);
});

test("Report that cannot be sent", async () => {
  let sent = 0;
  // Not a mock of the test runner, which waits for the promises that it gives.
  const send = (): Promise<void> => {
    sent += 1;
    return Promise.reject("the shell refuses it");
  };
  const page = new EventTarget();
  watchUnexpectedErrors(createSSRApp({}), page, errorReporter({ send }));
  const unhandled: unknown[] = [];
  // As a browser does: a promise that nobody waits for is an event of the page. Only once, since a
  // refusal that is reported is refused again, without end.
  const tellPage = (reason: unknown): void => {
    unhandled.push(reason);
    page.dispatchEvent(unhandledRejection(reason));
  };
  process.once("unhandledRejection", tellPage);

  page.dispatchEvent(new ErrorEvent("error", { error: new TypeError(WORDS) }));
  await settled();
  process.off("unhandledRejection", tellPage);

  expect({ sent, unhandled }).toEqual({ sent: 1, unhandled: [] });
});
