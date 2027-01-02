// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The commands of the tests in a page that send real input through the DevTools protocol of the
// Chrome that runs them. A key or a press made in the page goes around what the browser does with it,
// such as where Tab goes. They take a named key or a point, and nothing that the page could run.
import type { BrowserCommand } from "vite-plus/test/node";

/** What Chrome needs to know of each key that a test can send. */
const KEYS = {
  Tab: { key: "Tab", code: "Tab", windowsVirtualKeyCode: 9 },
  PageDown: { key: "PageDown", code: "PageDown", windowsVirtualKeyCode: 34 },
  // A key that writes a character, or presses a button, says which text it gives.
  Space: { key: " ", code: "Space", windowsVirtualKeyCode: 32, text: " " },
  Enter: { key: "Enter", code: "Enter", windowsVirtualKeyCode: 13, text: "\r" },
} as const;

export type NamedKey = keyof typeof KEYS;

export type MotionPreference = "reduce" | "no-preference";

declare module "vite-plus/test/browser" {
  interface BrowserCommands {
    pressKey: (key: NamedKey) => Promise<void>;
    /** A press of the main button at a point of the window, not of the frame of the test. */
    pressAt: (x: number, y: number) => Promise<void>;
    /** What the system asks of motion, until another call; `null` takes it back. */
    preferMotion: (preference: MotionPreference | null) => Promise<void>;
    /** A system that shows its own colours only, until another call with `false`. */
    forceColours: (forced: boolean) => Promise<void>;
  }
}

interface DevToolsCall {
  readonly method:
    | "Input.dispatchKeyEvent"
    | "Input.dispatchMouseEvent"
    | "Emulation.setEmulatedMedia";
  readonly params: Readonly<
    Record<string, string | number | readonly Readonly<Record<string, string>>[]>
  >;
}

const addressIn = (target: unknown): string | undefined => {
  if (typeof target !== "object" || target === null) {
    return undefined;
  }
  const isTests =
    "url" in target && typeof target.url === "string" && target.url.includes("/__vitest_test__/");
  return isTests &&
    "webSocketDebuggerUrl" in target &&
    typeof target.webSocketDebuggerUrl === "string"
    ? target.webSocketDebuggerUrl
    : undefined;
};

const pageSocket = async (): Promise<string> => {
  const port = Number(process.env["PAGE_TESTS_DEVTOOLS_PORT"]);
  const response = await fetch(`http://127.0.0.1:${port}/json/list`);
  const targets: unknown = await response.json();
  const address = Array.isArray(targets)
    ? targets.map((target: unknown) => addressIn(target)).find((found) => found !== undefined)
    : undefined;
  if (address === undefined) {
    throw new Error("The browser has no page of tests");
  }
  return address;
};

const opened = (socket: WebSocket): Promise<void> =>
  new Promise((resolve, reject) => {
    socket.addEventListener("open", () => resolve());
    socket.addEventListener("error", () => reject(new Error("No connection with the browser")));
  });

const isReplyTo = (reply: unknown, id: number): reply is object =>
  typeof reply === "object" && reply !== null && "id" in reply && reply.id === id;

/** Sends one call and waits until the browser has done it. */
const done = (socket: WebSocket, id: number, call: DevToolsCall): Promise<void> =>
  new Promise((resolve, reject) => {
    socket.addEventListener("close", () => reject(new Error("The browser closed the connection")));
    socket.addEventListener("message", ({ data }) => {
      const reply: unknown = JSON.parse(String(data));
      if (!isReplyTo(reply, id)) {
        return;
      }
      if ("error" in reply) {
        reject(new Error(`${call.method}: ${JSON.stringify(reply.error)}`));
        return;
      }
      resolve();
    });
    socket.send(JSON.stringify({ id, ...call }));
  });

const send = async (calls: readonly DevToolsCall[]): Promise<void> => {
  const socket = new WebSocket(await pageSocket());
  try {
    await opened(socket);
    for (const [id, call] of calls.entries()) {
      await done(socket, id, call);
    }
  } finally {
    socket.close();
  }
};

const isNamedKey = (key: unknown): key is NamedKey =>
  typeof key === "string" && Object.hasOwn(KEYS, key);

const isCoordinate = (value: unknown): value is number =>
  typeof value === "number" && Number.isFinite(value) && value >= 0;

const pressKey: BrowserCommand<[key: unknown]> = async (_context, key) => {
  if (!isNamedKey(key)) {
    throw new Error("Not a key that a test can send");
  }
  const params = KEYS[key];
  await send([
    // Chrome gives the text of a key, and what a button does with it, only on a `keyDown`.
    {
      method: "Input.dispatchKeyEvent",
      params: { type: "text" in params ? "keyDown" : "rawKeyDown", ...params },
    },
    { method: "Input.dispatchKeyEvent", params: { type: "keyUp", ...params } },
  ]);
};

const OFF_THE_PAGE = { x: 100_000, y: 100_000 };

const pressAt: BrowserCommand<[x: unknown, y: unknown]> = async (_context, x, y) => {
  if (!isCoordinate(x) || !isCoordinate(y)) {
    throw new Error("Not a point of the window");
  }
  const press = { x, y, button: "left", clickCount: 1 };
  await send([
    { method: "Input.dispatchMouseEvent", params: { type: "mouseMoved", x, y } },
    { method: "Input.dispatchMouseEvent", params: { type: "mousePressed", ...press } },
    { method: "Input.dispatchMouseEvent", params: { type: "mouseReleased", ...press } },
    // Off the page, or the browser would point at whatever a later test draws there.
    { method: "Input.dispatchMouseEvent", params: { type: "mouseMoved", ...OFF_THE_PAGE } },
  ]);
};

/** Kept open, since the browser takes an emulated setting back when who asked for it leaves. */
let emulation: WebSocket | undefined;

/** One feature of the system is emulated at a time, and no feature takes it back. */
const emulate = async (feature?: Readonly<Record<string, string>>): Promise<void> => {
  emulation?.close();
  emulation = undefined;
  if (feature === undefined) {
    return;
  }
  const socket = new WebSocket(await pageSocket());
  await opened(socket);
  emulation = socket;
  await done(socket, 0, {
    method: "Emulation.setEmulatedMedia",
    params: { features: [feature] },
  });
};

const preferMotion: BrowserCommand<[preference: unknown]> = async (_context, preference) => {
  const isPreference = preference === "reduce" || preference === "no-preference";
  await emulate(isPreference ? { name: "prefers-reduced-motion", value: preference } : undefined);
};

const forceColours: BrowserCommand<[forced: unknown]> = async (_context, forced) => {
  await emulate(forced === true ? { name: "forced-colors", value: "active" } : undefined);
};

export const realInput = { pressKey, pressAt, preferMotion, forceColours };
