// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The built guide, served by the server of the tests itself, so that a frame has the origin of the
// test and can be read. It answers as the host does, with the headers of the built folder.
import { existsSync, readFileSync, statSync } from "node:fs";
import type { IncomingMessage, ServerResponse } from "node:http";
import { extname, join, resolve } from "node:path";

import type { Plugin } from "vite-plus";

const BUILT = resolve(import.meta.dirname, "../.vitepress/dist");
const HEADERS = join(BUILT, "_headers");

const TYPES: Readonly<Record<string, string>> = {
  ".css": "text/css; charset=utf-8",
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".json": "application/json",
  ".svg": "image/svg+xml",
  ".txt": "text/plain; charset=utf-8",
  ".woff2": "font/woff2",
};

/** The one rule of the file, for every address. A test is a frame of its own origin. */
const builtHeaders = (): (readonly [string, string])[] =>
  Array.from(readFileSync(HEADERS, "utf8").matchAll(/^ +([\w-]+): (.+)$/gm), (line) => [
    line[1] ?? "",
    (line[2] ?? "").replace("frame-ancestors 'none'", "frame-ancestors 'self'"),
  ]);

const fileFor = (path: string): string => {
  if (path === "/") {
    return "index.html";
  }
  return extname(path) === "" ? `${path.slice(1)}.html` : path.slice(1);
};

/** The addresses under `@` and `__` are those of the server of the tests. */
const isPage = (path: string): boolean =>
  !path.startsWith("/@") && !path.startsWith("/__") && ["", ".html"].includes(extname(path));

const send = (response: ServerResponse, status: number, file: string): void => {
  response.statusCode = status;
  for (const [name, value] of builtHeaders()) {
    response.setHeader(name, value);
  }
  response.setHeader("Content-Type", TYPES[extname(file)] ?? "application/octet-stream");
  response.end(readFileSync(join(BUILT, file)));
};

const serve = (request: IncomingMessage, response: ServerResponse, next: () => void): void => {
  const url = request.url ?? "/";
  // The page that runs a test is at `/` too, and names its session.
  if (url.startsWith("/?sessionId=")) {
    next();
    return;
  }
  const path = decodeURIComponent(url.replace(/[?#].*$/, ""));
  if (path.split("/").includes("..")) {
    response.statusCode = 400;
    response.end();
    return;
  }
  const file = fileFor(path);
  const found = join(BUILT, file);
  if (existsSync(found) && statSync(found).isFile()) {
    send(response, 200, file);
  } else if (isPage(path)) {
    send(response, 404, "404.html");
  } else {
    next();
  }
};

export const serveBuilt = (): Plugin => ({
  name: "serve-built-guide",
  // Before the server of the tests, which would answer `/` with its own page.
  enforce: "pre",
  configureServer: {
    order: "pre",
    handler(server) {
      if (!existsSync(HEADERS)) {
        throw new Error(`the guide is not built: no ${HEADERS}`);
      }
      server.middlewares.use(serve);
    },
  },
});
