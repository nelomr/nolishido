// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/**
 * The sample catalog of a library and its expected previews, read from
 * `crates/core/pack/tests/golden/`, where the native tests read them too, and how a preview of it
 * ended.
 */

import { readFileSync } from "node:fs";

import { PreviewError } from "../src/index.ts";

const GOLDEN = "../../../../crates/core/pack/tests/golden/";

/** The text of the sample catalog. The faults that give a line and a column count them here. */
export const SAMPLE_CATALOG_TEXT = readFileSync(
  new URL(`${GOLDEN}sample_catalog.json`, import.meta.url),
  "utf8",
);

const SAMPLE_PREVIEWS_TEXT = readFileSync(
  new URL(`${GOLDEN}sample_previews.json`, import.meta.url),
  "utf8",
);

export type JsonObject = Record<string, unknown>;

export interface AnswerCase {
  readonly type: string;
  readonly language: string;
  readonly inputs: Record<string, string>;
  readonly response: string;
  readonly refused: boolean;
  readonly lines: unknown[];
  readonly fields: unknown[];
}

/** An accepted request has `request`; a refused one has `code` and, when one is named, `input`. */
export interface RequestCase {
  readonly type: string;
  readonly inputs: Record<string, string>;
  readonly request?: string;
  readonly code?: string;
  readonly input?: string;
}

export interface FaultCase {
  readonly find: string;
  readonly replace: string;
  readonly code: string;
  readonly at: string;
}

export interface PatternCase {
  readonly pattern: string;
  readonly code?: string;
}

/** How a preview ended, and every text of what it threw. */
export interface Ending {
  readonly outcome: JsonObject;
  readonly message: string;
  readonly texts: readonly string[];
}

export function bytes(text: string): Uint8Array {
  return new TextEncoder().encode(text);
}

function isJsonObject(value: unknown): value is JsonObject {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

export function objectValue(value: unknown): JsonObject {
  if (!isJsonObject(value)) {
    throw new TypeError("sample data: not a JSON object");
  }
  return value;
}

export function arrayValue(value: unknown): unknown[] {
  if (!Array.isArray(value)) {
    throw new TypeError("sample data: not an array");
  }
  return value;
}

function textValue(value: unknown): string {
  if (typeof value !== "string") {
    throw new TypeError("sample data: not a text");
  }
  return value;
}

function booleanValue(value: unknown): boolean {
  if (typeof value !== "boolean") {
    throw new TypeError("sample data: not a boolean");
  }
  return value;
}

/** The member `name` of `entry` as a text, as an object that lacks it when `entry` does. */
function optionalText<Name extends string>(
  entry: JsonObject,
  name: Name,
): Partial<Record<Name, string>> {
  const member: Partial<Record<Name, string>> = {};
  if (name in entry) {
    member[name] = textValue(entry[name]);
  }
  return member;
}

function inputsValue(value: unknown): Record<string, string> {
  return Object.fromEntries(
    Object.entries(objectValue(value)).map(([name, given]) => [name, textValue(given)]),
  );
}

function previewCases(list: "answers" | "requests" | "faults" | "patterns"): JsonObject[] {
  const previews = objectValue(JSON.parse(SAMPLE_PREVIEWS_TEXT));
  return arrayValue(previews[list]).map((entry) => objectValue(entry));
}

export function sampleAnswers(): AnswerCase[] {
  return previewCases("answers").map((entry) => ({
    type: textValue(entry.type),
    language: textValue(entry.language),
    inputs: inputsValue(entry.inputs),
    response: textValue(entry.response),
    refused: booleanValue(entry.refused),
    lines: arrayValue(entry.lines),
    fields: arrayValue(entry.fields),
  }));
}

export function sampleRequests(): RequestCase[] {
  return previewCases("requests").map((entry) => ({
    type: textValue(entry.type),
    inputs: inputsValue(entry.inputs),
    ...optionalText(entry, "request"),
    ...optionalText(entry, "code"),
    ...optionalText(entry, "input"),
  }));
}

export function sampleFaults(): FaultCase[] {
  return previewCases("faults").map((entry) => ({
    find: textValue(entry.find),
    replace: textValue(entry.replace),
    code: textValue(entry.code),
    at: textValue(entry.at),
  }));
}

export function samplePatterns(): PatternCase[] {
  return previewCases("patterns").map((entry) => ({
    pattern: textValue(entry.pattern),
    ...optionalText(entry, "code"),
  }));
}

/** The first answer case of the question type `type`. */
export function answerOf(type: string): AnswerCase {
  const found = sampleAnswers().find((entry) => entry.type === type);
  if (found === undefined) {
    throw new Error(`sample_previews.json: no answer of ${type}`);
  }
  return found;
}

/** The first accepted request case. */
export function acceptedRequest(): RequestCase & { readonly request: string } {
  for (const entry of sampleRequests()) {
    if (entry.request !== undefined) {
      return { ...entry, request: entry.request };
    }
  }
  throw new Error("sample_previews.json: no accepted request");
}

/** The bytes of the sample catalog changed by `edit`. */
export function sampleCatalogWith(edit: (catalog: JsonObject) => void): Uint8Array {
  const catalog = objectValue(JSON.parse(SAMPLE_CATALOG_TEXT));
  edit(catalog);
  return bytes(JSON.stringify(catalog));
}

/** The members `code`, `input` and `at` that the error has, and no other. */
function refusalMembers(error: PreviewError): JsonObject {
  const members: JsonObject = { thrown: "PreviewError", code: error.code };
  if ("input" in error) {
    members.input = error.input;
  }
  if ("at" in error) {
    members.at = error.at;
  }
  return members;
}

/** The message, stack, name and every own member of what was thrown. */
function errorTexts(error: Error): string[] {
  const own = Reflect.ownKeys(error).flatMap((key) => [
    String(key),
    String(Reflect.get(error, key)),
  ]);
  return [error.name, error.message, error.stack ?? "", ...own];
}

function thrownEnding(error: unknown): Ending {
  if (!(error instanceof Error)) {
    return { outcome: { thrown: typeof error }, message: "", texts: [] };
  }
  const outcome =
    error instanceof PreviewError ? refusalMembers(error) : { thrown: error.constructor.name };
  return { outcome, message: error.message, texts: errorTexts(error) };
}

/** How `preview` ended: what it returned, or what it threw. */
export function endingOf(preview: () => unknown): Ending {
  try {
    return { outcome: { returned: preview() }, message: "", texts: [] };
  } catch (error) {
    return thrownEnding(error);
  }
}

/** What `preview` returned, or the class of what it threw with the members a refusal has. */
export function outcomeOf(preview: () => unknown): JsonObject {
  return endingOf(preview).outcome;
}
