#!/usr/bin/env node
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Serves the files of `--dir` over plain HTTP on 127.0.0.1, on a port the system picks, for the
// updater end-to-end workflow. Once listening it writes the port to `--port-file`; every request
// appends `<method> <url> <status>` to `--log`. A GET of a file under `--dir` answers 200 with its
// bytes; anything else answers 404. Runs until killed.
//
//   node scripts/updater-e2e/serve-release.ts --dir <path> --port-file <path> --log <path>
import { appendFileSync, createReadStream, renameSync, statSync, writeFileSync } from "node:fs";
import { createServer, type IncomingMessage, type ServerResponse } from "node:http";
import { resolve, sep } from "node:path";

import { requiredOptions } from "./required-options.ts";

const option = requiredOptions(["dir", "port-file", "log"]);
const served = resolve(option("dir"));

/** The decoded path of `url`, `undefined` when it does not decode. */
function decodedPath(url: string): string | undefined {
  try {
    return decodeURIComponent(new URL(url, "http://127.0.0.1").pathname);
  } catch {
    return undefined;
  }
}

/** The file under the served directory that a GET of `url` names, `undefined` when none. */
function servedFile(url: string): string | undefined {
  const path = decodedPath(url);
  const file = path === undefined ? served : resolve(served, `.${path}`);
  const under = file.startsWith(`${served}${sep}`);
  return under && statSync(file, { throwIfNoEntry: false })?.isFile() === true ? file : undefined;
}

function answer(request: IncomingMessage, response: ServerResponse): void {
  const url = request.url ?? "/";
  const file = request.method === "GET" ? servedFile(url) : undefined;
  appendFileSync(
    option("log"),
    `${request.method ?? "-"} ${url} ${file === undefined ? 404 : 200}\n`,
  );
  if (file === undefined) {
    response.writeHead(404).end();
    return;
  }
  response.writeHead(200, {
    "content-length": statSync(file).size,
    "content-type": "application/octet-stream",
  });
  createReadStream(file).pipe(response);
}

const server = createServer(answer);
server.listen(0, "127.0.0.1", () => {
  const address = server.address();
  if (address === null || typeof address === "string") {
    throw new Error("the server listens on no port");
  }
  const portFile = option("port-file");
  writeFileSync(`${portFile}.partial`, `${address.port}\n`);
  renameSync(`${portFile}.partial`, portFile);
});
