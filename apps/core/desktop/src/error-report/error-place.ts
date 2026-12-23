// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

const KIND = /^[A-Za-z0-9_.$]+$/;
const FRAME_START = "    at ";
const PLACE_IN_A_SCRIPT = /\/assets\/([A-Za-z0-9_.-]+\.js:\d+:\d+)\)?$/;

/** V8 writes the kind and the message before the frames of a stack; WebKit writes only the frames. */
export const stacksBeginWithTheMessage = (probe: Error): boolean =>
  probe.stack?.startsWith(`${probe.name}: ${probe.message}`) === true;

/** What the engine that runs this does. */
export const STACKS_BEGIN_WITH_THE_MESSAGE: boolean = stacksBeginWithTheMessage(new Error("probe"));

/**
 * The lines after the message. There is no answer if the stack is not exactly a kind, the message as
 * it is now and frames: then a part of the message could be among the lines.
 */
const framesAfterMessage = (stack: string, message: string): readonly string[] | undefined => {
  const written = message === "" ? "\n" : `: ${message}\n`;
  // A kind has no colon and no line break, so what follows it is the first `written`. If there is
  // none, what is left cannot be both a kind and frames.
  const end = stack.indexOf(written);
  const frames = stack.slice(end + written.length).split("\n");
  const isWhole =
    KIND.test(stack.slice(0, end)) && frames.every((line) => line.startsWith(FRAME_START));
  return isWhole ? frames : undefined;
};

/** The place in the code where an error was made, read from the frames of its stack alone. */
export const placeOf = (error: Error, messageFirst: boolean): string => {
  const { stack, message } = error;
  if (stack === undefined) {
    return "unknown";
  }
  const frames = messageFirst ? framesAfterMessage(stack, message) : stack.split("\n");
  const places = frames?.map((frame) => PLACE_IN_A_SCRIPT.exec(frame)?.[1]);
  return places?.find((place) => place !== undefined) ?? "unknown";
};
