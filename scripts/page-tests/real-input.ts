// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The command of the tests in a page that moves the real pointer, through the DevTools protocol of
// the Chrome that runs them: an event made in the page does not put anything under the pointer. It
// takes a point, and nothing that the page could run.
import type { BrowserCommand } from "vite-plus/test/node";

declare module "vite-plus/test/browser" {
  interface BrowserCommands {
    /** The pointer goes to a point of the window and stays there, with no button down. */
    moveTo: (x: number, y: number) => Promise<void>;
  }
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

const isReply = (reply: unknown): reply is object =>
  typeof reply === "object" && reply !== null && "id" in reply && reply.id === 0;

/** Sends the move and waits until the browser has done it. */
const moved = (socket: WebSocket, x: number, y: number): Promise<void> =>
  new Promise((resolve, reject) => {
    socket.addEventListener("close", () => reject(new Error("The browser closed the connection")));
    socket.addEventListener("message", ({ data }) => {
      const reply: unknown = JSON.parse(String(data));
      if (!isReply(reply)) {
        return;
      }
      if ("error" in reply) {
        reject(new Error(`the pointer did not move: ${JSON.stringify(reply.error)}`));
        return;
      }
      resolve();
    });
    const params = { type: "mouseMoved", x, y };
    socket.send(JSON.stringify({ id: 0, method: "Input.dispatchMouseEvent", params }));
  });

const isCoordinate = (value: unknown): value is number =>
  typeof value === "number" && Number.isFinite(value) && value >= 0;

const moveTo: BrowserCommand<[x: unknown, y: unknown]> = async (_context, x, y) => {
  if (!isCoordinate(x) || !isCoordinate(y)) {
    throw new Error("Not a point of the window");
  }
  const socket = new WebSocket(await pageSocket());
  try {
    await opened(socket);
    await moved(socket, x, y);
  } finally {
    socket.close();
  }
};

export const realInput = { moveTo };
