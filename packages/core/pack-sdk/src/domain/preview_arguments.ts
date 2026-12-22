// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** What a preview is made from, beside the catalog. */
export type AnswerRequest = {
  /** The id of the question type. */
  readonly type: string;
  /** The language to answer in. */
  readonly language: string;
  /** The value of each input, by its name. */
  readonly inputs: Readonly<Record<string, string>>;
  /** The response body, as received. */
  readonly response: Uint8Array;
};

/** The arguments of an answer preview, checked: `inputs` is each name followed by its value. */
export type AnswerArguments = Omit<AnswerRequest, "inputs"> & { readonly inputs: string[] };

/** The arguments of a request preview, checked. */
export type RequestArguments = Pick<AnswerArguments, "type" | "inputs">;

/**
 * A copy of `value`, when it is bytes. The wasm glue trusts the `length` member of what it is handed,
 * which an object may define for itself; a copy has only its real length. The text of the error names
 * the argument and holds no value.
 */
function bytesArgument(argument: "catalog" | "response", value: unknown): Uint8Array {
  if (!(value instanceof Uint8Array)) {
    throw new TypeError(`${argument} must be a Uint8Array`);
  }
  return new Uint8Array(value);
}

/** `value`, when it is a text. */
function textArgument(argument: "type" | "language", value: unknown): string {
  if (typeof value !== "string") {
    throw new TypeError(`${argument} must be a string`);
  }
  return value;
}

/** Whether `value` is an object whose prototype is `Object.prototype` or `null`. */
function isPlainObject(value: unknown): value is object {
  if (typeof value !== "object" || value === null) {
    return false;
  }
  const prototype: unknown = Object.getPrototypeOf(value);
  return prototype === Object.prototype || prototype === null;
}

/**
 * The value of an input as the wasm takes it. A lone surrogate would arrive as another character, so
 * such a value is handed over as an empty text, which every kind refuses.
 */
function inputValue(value: unknown): string {
  if (typeof value !== "string") {
    throw new TypeError("inputs must hold only strings");
  }
  return value.isWellFormed() ? value : "";
}

/** The own members of `inputs` as a flat list, each name followed by its value. */
function flatInputs(inputs: unknown): string[] {
  if (!isPlainObject(inputs)) {
    throw new TypeError("inputs must be a plain object");
  }
  return Object.entries(inputs).flatMap(([name, value]) => [name, inputValue(value)]);
}

/** The catalog of a preview. Throws a `TypeError` when it is of another type. */
export function catalogArgument(catalog: unknown): Uint8Array {
  return bytesArgument("catalog", catalog);
}

/** The arguments of a request preview. Throws a `TypeError` for one of another type. */
export function requestArguments({
  type,
  inputs,
}: Pick<AnswerRequest, "type" | "inputs">): RequestArguments {
  return { type: textArgument("type", type), inputs: flatInputs(inputs) };
}

/** The arguments of an answer preview. Throws a `TypeError` for one of another type. */
export function answerArguments(preview: AnswerRequest): AnswerArguments {
  const { type, language, inputs, response } = preview;
  return {
    type: textArgument("type", type),
    language: textArgument("language", language),
    inputs: flatInputs(inputs),
    response: bytesArgument("response", response),
  };
}
