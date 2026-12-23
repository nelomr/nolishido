// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The place of an error, read from stacks written as V8 writes them, with the message first, and from
// stacks that WebKit gave in a built app, which have only frames. A message can hold what a person
// typed, so whatever comes out of one is a leak, also when it looks like a place.

import { describe, expect, test, vi } from "vite-plus/test";

import { placeOf, stacksBeginWithTheMessage } from "../src/error-report/error-place.ts";

const WORDS = "cannot read http://tauri.localhost/assets/words-of-the-user.js:7:7";

/** A message whose lines look like the frames of V8. */
const QUOTED_STACK = [
  "cannot read the answer",
  "    at typed (http://tauri.localhost/assets/words-of-the-user.js:7:7)",
  "    at http://tauri.localhost/assets/words-of-the-user.js:8:8",
].join("\n");

const V8_FRAMES = [
  "    at read (http://tauri.localhost/assets/index-BX3kQ1.js:1:20431)",
  "    at http://tauri.localhost/assets/index-BX3kQ1.js:1:93152",
];
const V8_PLACE = "index-BX3kQ1.js:1:20431";

const errorWith = (message: string, stack: string): Error =>
  Object.assign(new TypeError(message), { stack });

const errorWithoutStack = (): Error =>
  Object.defineProperty(new TypeError(WORDS), "stack", { value: undefined });

/** An error whose stack V8 wrote while its message was `written`, and that now has `message`. */
const v8Error = (written: string, frames: readonly string[], message = written): Error => {
  const heading = written === "" ? "TypeError" : `TypeError: ${written}`;
  return errorWith(message, [heading, ...frames].join("\n"));
};

describe("Message stays out of the report", () => {
  test.each([
    { form: "a path in the message", message: WORDS, frames: V8_FRAMES, place: V8_PLACE },
    { form: "a path and no frames", message: WORDS, frames: [], place: "unknown" },
    { form: "several lines", message: QUOTED_STACK, frames: V8_FRAMES, place: V8_PLACE },
    { form: "several lines and no frames", message: QUOTED_STACK, frames: [], place: "unknown" },
    { form: "an empty message", message: "", frames: V8_FRAMES, place: V8_PLACE },
  ])("V8, $form", ({ message, frames, place }) => {
    expect(placeOf(v8Error(message, frames), true)).toBe(place);
  });

  test.each([
    {
      form: "an error of our own",
      message: "the answer has no version",
      stack: [
        "eb@tauri://localhost/assets/index-CZy7PlGY.js:1:93199",
        "_6@tauri://localhost/assets/index-CZy7PlGY.js:1:93152",
        "module code@tauri://localhost/assets/index-CZy7PlGY.js:1:93265",
      ],
      place: "index-CZy7PlGY.js:1:93199",
    },
    {
      form: "an error of the engine",
      message: "undefined is not an object (evaluating 'answer.version')",
      stack: [
        "tb@tauri://localhost/assets/index-CZy7PlGY.js:1:93253",
        "_6@tauri://localhost/assets/index-CZy7PlGY.js:1:93152",
        "module code@tauri://localhost/assets/index-CZy7PlGY.js:1:93278",
      ],
      place: "index-CZy7PlGY.js:1:93253",
    },
    {
      form: "a path in the message",
      message: WORDS,
      stack: [
        "@tauri://localhost/assets/index-CZy7PlGY.js:1:93327",
        "_6@tauri://localhost/assets/index-CZy7PlGY.js:1:93152",
        "module code@tauri://localhost/assets/index-CZy7PlGY.js:1:93294",
      ],
      place: "index-CZy7PlGY.js:1:93327",
    },
  ])("WebKit, $form", ({ message, stack, place }) => {
    expect(placeOf(errorWith(message, stack.join("\n")), false)).toBe(place);
  });
});

describe("Message that cannot be told from the stack", () => {
  test.each([
    { form: "changed", written: WORDS, message: "the file cannot be read" },
    { form: "emptied", written: WORDS, message: "" },
    { form: "cut short in a line", written: WORDS, message: "cannot read" },
    {
      form: "cut short before a frame in the same line",
      written: "cannot read     at typed (http://tauri.localhost/assets/words-of-the-user.js:7:7)",
      message: "cannot read",
    },
    { form: "cut at its start", written: `${WORDS}: not a number`, message: "not a number" },
    {
      form: "cut short at the end of a line",
      written: "cannot read\nhttp://tauri.localhost/assets/words-of-the-user.js:7:7",
      message: "cannot read",
    },
  ])("V8, $form later", ({ written, message }) => {
    expect(placeOf(v8Error(written, V8_FRAMES, message), true)).toBe("unknown");
  });

  // The first lines of the stack are "TypeError: cannot read" and a frame that the message holds. What
  // is taken out as the message must be the message, and not as many characters or lines.
  test.each([
    { form: "a shorter text", message: "no file" },
    { form: "a text as long as its first line", message: "cannot find" },
    { form: "a text as long as the first line of the stack", message: "the file is not there" },
  ])("V8, a message that quotes a frame changed later to $form", ({ message }) => {
    const written = "cannot read\n    at x (http://tauri.localhost/assets/words.js:1:1)";

    expect(placeOf(v8Error(written, V8_FRAMES, message), true)).toBe("unknown");
  });

  test("V8, a kind with words in it", () => {
    const heading = "words of the user: not a number";
    const error = errorWith("not a number", [heading, ...V8_FRAMES].join("\n"));

    expect(placeOf(error, true)).toBe("unknown");
  });
});

describe("Place of the code", () => {
  test("is that of the first frame in a script of the app", () => {
    const frames = ["    at JSON.parse (<anonymous>)", "    at new Promise (<anonymous>)"];

    expect(placeOf(v8Error("not a number", [...frames, ...V8_FRAMES]), true)).toBe(V8_PLACE);
  });

  test("has the whole number of its line", () => {
    const frames = ["    at read (http://tauri.localhost/assets/index.js:12:20431)"];

    expect(placeOf(v8Error("not a number", frames), true)).toBe("index.js:12:20431");
  });

  test.each([
    { form: "a script from elsewhere", address: "http://tauri.localhost/other/index.js:1:20431" },
    { form: "a file that is no script", address: "http://tauri.localhost/assets/index.css:1:20" },
    { form: "a name with other characters", address: "http://tauri.localhost/assets/a b.js:1:20" },
    { form: "no column", address: "http://tauri.localhost/assets/index-BX3kQ1.js:1" },
    { form: "more after it", address: "http://tauri.localhost/assets/index.js:1:20431 typed" },
  ])("is unknown with $form", ({ address }) => {
    expect(placeOf(v8Error("not a number", [`    at read (${address})`]), true)).toBe("unknown");
  });

  test("is unknown with no stack", () => {
    const error = errorWithoutStack();

    expect([placeOf(error, true), placeOf(error, false)]).toEqual(["unknown", "unknown"]);
  });
});

test("Engine that writes the message at the start of the stack, and one that does not", () => {
  const inWebKit = errorWith("probe", "@tauri://localhost/assets/index-CZy7PlGY.js:1:93327");

  expect({
    inV8: stacksBeginWithTheMessage(v8Error("probe", V8_FRAMES)),
    inWebKit: stacksBeginWithTheMessage(inWebKit),
    withNoStack: stacksBeginWithTheMessage(errorWithoutStack()),
  }).toEqual({ inV8: true, inWebKit: false, withNoStack: false });
});

test("Engine of these tests, which is V8, writes the message at the start of the stack", async () => {
  // The test runner writes the stacks in place of the engine, and not in the same form when the message
  // is empty. The app has only the engine, so the engine is asked again without the runner.
  const ofTheRunner: unknown = Reflect.get(Error, "prepareStackTrace");
  vi.resetModules();
  Reflect.set(Error, "prepareStackTrace", undefined);
  try {
    const { STACKS_BEGIN_WITH_THE_MESSAGE } = await import("../src/error-report/error-place.ts");

    expect(STACKS_BEGIN_WITH_THE_MESSAGE).toBe(true);
  } finally {
    Reflect.set(Error, "prepareStackTrace", ofTheRunner);
  }
});
