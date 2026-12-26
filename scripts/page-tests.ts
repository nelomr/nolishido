#!/usr/bin/env node
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Runs the tests in a page of the package of the current folder in a Chrome with no window, and with
// a profile of its own, so that it never touches the one of a person. Vitest has no provider for a
// browser with no window among those it brings, so it only serves the page, and the browser is ours.
// Any doubt fails: no browser, no address, no test or a browser that dies.
import { type ChildProcess, spawn } from "node:child_process";
import { existsSync } from "node:fs";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { stripVTControlCharacters } from "node:util";

import { chromePlaces, testsAddressIn } from "./page-tests/chrome-place.ts";

/** How long the browser and the server of the page have to be ready. */
const READY_MS = 60_000;
/** How long what is stopped has to end by itself. */
const STOP_MS = 5000;
const POLL_MS = 100;

const started: ChildProcess[] = [];
let stopping = false;
/** Rejected by what ends the run from outside it: a signal, the limit or the browser. */
const cut = Promise.withResolvers<never>();
let exitCodeOfCut = 1;

/** Each one leads a group of its own, so that it is stopped with all that it starts. */
const start = (command: string, args: string[], env = process.env): ChildProcess => {
  if (stopping) {
    throw new Error("the run is ending");
  }
  const child = spawn(command, args, { detached: true, env, stdio: ["ignore", "pipe", "pipe"] });
  child.on("error", (error) => cut.reject(error));
  started.push(child);
  return child;
};

/** False once nothing is left of the group. */
const signalled = (leader: number, signal: NodeJS.Signals | 0): boolean => {
  try {
    return process.kill(-leader, signal);
  } catch {
    return false;
  }
};

const stop = async ({ pid }: ChildProcess): Promise<void> => {
  if (pid === undefined || !signalled(pid, "SIGTERM")) {
    return;
  }
  for (let waited = 0; signalled(pid, 0) && waited < STOP_MS; waited += POLL_MS) {
    await sleep(POLL_MS);
  }
  signalled(pid, "SIGKILL");
};

const startChrome = (path: string, profile: string): void => {
  const chrome = start(path, [
    "--headless=new",
    `--user-data-dir=${profile}`,
    "--remote-debugging-port=0",
    "--no-first-run",
    // A new profile asks nothing of the keychain of the computer.
    "--use-mock-keychain",
    "--password-store=basic",
  ]);
  let said = "";
  chrome.stdout?.resume();
  chrome.stderr?.on("data", (data: Buffer) => (said = `${said}${String(data)}`.slice(-2000)));
  chrome.on("close", (code, signal) =>
    cut.reject(new Error(`the browser ended (${code ?? signal}): ${path}\n${said}`)),
  );
};

/** The port that Chrome chose, which it writes in its profile once it listens. */
const devToolsPort = async (profile: string): Promise<number> => {
  while (!stopping) {
    const text = await readFile(join(profile, "DevToolsActivePort"), "utf8").catch(() => "");
    const [port, path] = text.split("\n");
    if (path !== undefined && path !== "") {
      return Number(port);
    }
    await sleep(POLL_MS);
  }
  throw new Error("the run is ending");
};

const openPage = async (port: number, address: string): Promise<void> => {
  const opening = `http://127.0.0.1:${port}/json/new?${encodeURIComponent(address)}`;
  const response = await fetch(opening, { method: "PUT" });
  if (!response.ok) {
    throw new Error(`the browser did not open the page (${response.status})`);
  }
};

/** The exit code of Vitest, whose page is opened in the browser once it says where it is. */
const vitestRun = (port: number, ready: () => void): Promise<number> => {
  const vp = resolve("node_modules/vite-plus/bin/vp");
  const env = { ...process.env, BROWSER: "none", PAGE_TESTS_DEVTOOLS_PORT: String(port) };
  const args = [vp, "test", "run", "--config", "vite.browser.config.ts"];
  const vitest = start(process.execPath, args, env);
  let output = "";
  let opened: Promise<void> | undefined;
  vitest.stderr?.pipe(process.stderr);
  vitest.stdout?.on("data", (data: Buffer) => {
    process.stdout.write(data);
    if (opened !== undefined) {
      return;
    }
    output += String(data);
    const address = testsAddressIn(stripVTControlCharacters(output));
    if (address !== undefined) {
      opened = openPage(port, address).then(ready, (error: unknown) => cut.reject(error));
    }
  });
  return new Promise((done) => {
    vitest.on("close", (code) => {
      if (opened === undefined) {
        console.error("page tests: Vitest ended with no address of a page to open");
        done(1);
        return;
      }
      done(code ?? 1);
    });
  });
};

const run = async (chrome: string, profile: string): Promise<number> => {
  const limit = setTimeout(
    () => cut.reject(new Error(`no page of tests in ${READY_MS / 1000} s`)),
    READY_MS,
  );
  try {
    startChrome(chrome, profile);
    const port = await devToolsPort(profile);
    return await vitestRun(port, () => clearTimeout(limit));
  } finally {
    clearTimeout(limit);
  }
};

const main = async (): Promise<number> => {
  const places = chromePlaces(process.env["CHROME_PATH"], process.platform);
  const chrome = places.find((place) => existsSync(place));
  if (chrome === undefined) {
    const looked = places.join(", ") || `no usual place in ${process.platform}`;
    console.error(`page tests: no browser. Looked for: ${looked}. CHROME_PATH names another.`);
    return 1;
  }
  const signals = [["SIGHUP", 129] as const, ["SIGINT", 130] as const, ["SIGTERM", 143] as const];
  for (const [signal, code] of signals) {
    process.on(signal, () => {
      exitCodeOfCut = code;
      cut.reject(new Error(`stopped by ${signal}`));
    });
  }
  const profile = await mkdtemp(join(tmpdir(), "page-tests-"));
  try {
    return await Promise.race([run(chrome, profile), cut.promise]);
  } catch (error) {
    console.error(`page tests: ${error instanceof Error ? error.message : String(error)}`);
    return exitCodeOfCut;
  } finally {
    stopping = true;
    // The browser last, so that Vitest does not lose it while it ends.
    for (const child of started.toReversed()) {
      await stop(child);
    }
    await rm(profile, { recursive: true, force: true, maxRetries: 5 });
  }
};

process.exit(await main());
