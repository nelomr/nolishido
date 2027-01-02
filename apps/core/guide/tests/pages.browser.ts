// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The built pages, served with their headers and read in frames of the origin of the test.
import { afterEach, expect, test, vi } from "vite-plus/test";

import repositoryManifest from "../../../../package.json";

const PAGES = Object.keys(import.meta.glob("../pages/*.md", { query: "?raw" })).map((file) =>
  file.slice("../pages/".length, -".md".length),
);
const addressOf = (name: string): string => (name === "index" ? "/" : `/${name}`);

/** A word of one page alone, and the part of that page which has it. */
const WORD = "rustup";
const PART = "/start#get-started";

/** What the button of each page that has one says after one press. */
const PRESSED = new Map([["components", "Book reserved"]]);

/** How long after what breaks the policy its report can still come. */
const REPORT_MS = 500;

const frames: HTMLIFrameElement[] = [];

afterEach(() => {
  for (const frame of frames.splice(0)) {
    frame.remove();
  }
});

type View = Window & typeof globalThis;

/** The page in a window of that width, once it is alive and has its fonts. */
const openPage = async (path: string, width: number): Promise<View> => {
  const frame = document.createElement("iframe");
  frame.style.cssText = `width: ${width}px; height: 800px; border: 0`;
  const loaded = new Promise((resolve) => frame.addEventListener("load", resolve, { once: true }));
  frame.src = path;
  frames.push(frame);
  document.body.append(frame);
  await loaded;
  const view = frame.contentDocument?.defaultView;
  if (!view) {
    throw new Error(`${path} has no window`);
  }
  await vi.waitFor(
    () => {
      if (!("__vue_app__" in (view.document.querySelector("#app") ?? {}))) {
        throw new Error(`${path} has not started`);
      }
    },
    { timeout: 5000 },
  );
  await view.document.fonts.ready;
  return view;
};

/** A press where the element is drawn, so that what is hidden or covered is not pressed. */
const pointAt = (view: View, selector: string): void => {
  const box = view.document.querySelector(selector)?.getBoundingClientRect() ?? new DOMRect();
  const there = view.document.elementFromPoint(box.x + box.width / 2, box.y + box.height / 2);
  if (there instanceof view.HTMLElement) {
    there.click();
  }
};

const press = (view: View, on: Element, key: string, ctrlKey = false): void => {
  on.dispatchEvent(new view.KeyboardEvent("keydown", { key, ctrlKey, bubbles: true }));
};

const resultsOf = (view: View): (string | null)[] =>
  Array.from(view.document.querySelectorAll(".VPLocalSearchBox a.result"), (result) =>
    result.getAttribute("href"),
  );

/** Writes the word where the focus is, once the search has taken it, and waits for the result. */
const writeWord = async (view: View): Promise<HTMLInputElement> => {
  await expect
    .poll(() => view.document.activeElement?.getAttribute("type"), { timeout: 5000 })
    .toBe("search");
  const field = view.document.activeElement;
  if (!(field instanceof view.HTMLInputElement)) {
    throw new Error("the search has no field");
  }
  field.value = WORD;
  field.dispatchEvent(new view.Event("input", { bubbles: true }));
  await expect.poll(() => resultsOf(view), { timeout: 5000 }).toContain(PART);
  return field;
};

const SEARCH_BUTTON = '.VPNavBarSearch button[aria-label="Search"]';

/** Where the window is, and whether the page that it draws there has the word. */
const opened = (view: View) => ({
  address: `${view.location.pathname}${view.location.hash}`,
  word: view.document.querySelector("main")?.textContent.includes(WORD) === true,
});

/** What a page has left on the device of the reader. */
const keptBy = (view: View) => ({
  local: Object.keys(view.localStorage),
  session: Object.keys(view.sessionStorage),
  cookie: view.document.cookie,
});

const pressButton = async (view: View): Promise<string | undefined> => {
  const button = view.document.querySelector<HTMLButtonElement>("main button.app-button");
  if (button === null) {
    return undefined;
  }
  const before = button.textContent;
  button.click();
  // A page that is not alive keeps its words, which the assertion then shows.
  await vi.waitUntil(() => button.textContent !== before, { timeout: 2000 }).catch(() => false);
  return button.textContent.trim();
};

const breachesOf = (view: View): string[] => {
  const observer = new view.ReportingObserver(() => {}, {
    types: ["csp-violation"],
    buffered: true,
  });
  observer.observe();
  const reports = observer.takeRecords();
  observer.disconnect();
  return reports.map((report) => JSON.stringify(report.body));
};

const requestsElsewhere = (view: View): string[] =>
  view.performance
    .getEntriesByType("resource")
    .map((entry) => entry.name)
    .filter((name) => !name.startsWith(`${view.location.origin}/`));

const used = async (name: string) => {
  const view = await openPage(addressOf(name), 1440);
  const button = await pressButton(view);
  pointAt(view, SEARCH_BUTTON);
  await writeWord(view);
  // Nothing tells that no report is coming, nor that no request is about to be made.
  await new Promise((resolve) => setTimeout(resolve, REPORT_MS));
  return { name, button, breaches: breachesOf(view), elsewhere: requestsElsewhere(view) };
};

test("Pages run under their policy", async () => {
  const seen = [];
  for (const name of PAGES) {
    seen.push(await used(name));
  }

  expect(seen).toEqual(
    PAGES.map((name) => ({ name, button: PRESSED.get(name), breaches: [], elsewhere: [] })),
  );
});

test("Guide on a narrow window", async () => {
  const windows = PAGES.flatMap((name) => [320, 390, 1440].map((width) => ({ name, width })));
  const seen = [];
  for (const { name, width } of windows) {
    const view = await openPage(addressOf(name), width);
    const root = view.document.documentElement;
    seen.push({ name, width, sideways: root.scrollWidth > root.clientWidth });
  }
  const longLines = [];
  for (const width of [320, 390, 1440]) {
    const view = await openPage(addressOf("app"), width);
    // The configuration of the app: its content security policy is one line longer than any window.
    const box =
      Array.from(view.document.querySelectorAll("main pre")).find((code) =>
        code.textContent.includes("default-src"),
      ) ?? view.document.body;
    longLines.push({
      width,
      longerThanItsBox: box.scrollWidth > box.clientWidth,
      overflow: view.getComputedStyle(box).overflowX,
    });
  }

  expect({ seen, longLines }).toEqual({
    seen: windows.map((window) => ({ ...window, sideways: false })),
    longLines: [320, 390, 1440].map((width) => ({
      width,
      longerThanItsBox: true,
      overflow: "auto",
    })),
  });
});

test("Developer searches a word", async () => {
  const pointed = await openPage("/", 1440);
  pointAt(pointed, SEARCH_BUTTON);
  await writeWord(pointed);
  pointAt(pointed, `.VPLocalSearchBox a.result[href="${PART}"]`);
  await expect
    .poll(() => opened(pointed), { timeout: 5000 })
    .toEqual({ address: PART, word: true });

  const typed = await openPage("/", 1440);
  press(typed, typed.document.body, "k", true);
  press(typed, await writeWord(typed), "Enter");
  await expect.poll(() => opened(typed), { timeout: 5000 }).toEqual({ address: PART, word: true });

  expect(keptBy(typed)).toEqual({ local: [], session: [], cookie: "" });
});

/** The line of the version: whether it is whole, inside the bar and with nothing over it. */
const versionInBar = (view: View) => {
  const bar = view.document.querySelector(".VPNavBar");
  const line = view.document.querySelector(".VPNavBar .guide-version");
  if (bar === null || line === null) {
    return { text: undefined };
  }
  const words = view.document.createRange();
  words.selectNodeContents(line);
  const box = words.getBoundingClientRect();
  const around = bar.getBoundingClientRect();
  const middle = box.top + box.height / 2;
  return {
    text: line.textContent,
    tooltip: line.closest("a")?.title,
    cut: line.scrollWidth > line.clientWidth || box.width === 0,
    inside:
      box.left >= around.left &&
      box.right <= Math.min(around.right, view.innerWidth) &&
      box.top >= around.top &&
      box.bottom <= around.bottom,
    covered: [box.left + 1, box.left + box.width / 2, box.right - 1].some(
      (x) => !line.contains(view.document.elementFromPoint(x, middle)),
    ),
  };
};

test("Developer sees the version that the guide is for", async () => {
  const widths = [390, 1440];
  const seen = [];
  for (const width of widths) {
    const view = await openPage("/start", width);
    seen.push({ width, ...versionInBar(view) });
  }

  const text = `Version ${repositoryManifest.version}`;
  expect(seen).toEqual(
    widths.map((width) => ({
      width,
      text,
      tooltip: `Nolishido Core ${text}`,
      cut: false,
      inside: true,
      covered: false,
    })),
  );
});
