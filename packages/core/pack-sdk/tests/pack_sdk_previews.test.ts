// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirement "Pack SDK previews answers and requests" (pack-authoring): the answer and the request of
// a question type of the sample catalog, as the native code gives them, and each refusal with its
// stable code and, for an input, its name and never its value.

import { describe, expect, it } from "vite-plus/test";

import { previewAnswer, previewRequest } from "../src/index.ts";
import {
  answerOf,
  bytes,
  endingOf,
  outcomeOf,
  SAMPLE_CATALOG_TEXT,
  sampleAnswers,
  sampleCatalogWith,
  sampleRequests,
  type JsonObject,
  type RequestCase,
} from "./sample_previews.ts";

const SAMPLE_CATALOG = bytes(SAMPLE_CATALOG_TEXT);

/** A refused request with what the user typed, which no part of the error may hold. */
interface TypedRefusal extends RequestCase {
  readonly typed: readonly string[];
}

/** `english`, a text or a list of texts, marked as French. */
function french(english: unknown): unknown {
  return Array.isArray(english) ? english.map((text) => french(text)) : `[fr]${String(english)}`;
}

/** Gives every text under `member` a French one, the English one marked. */
function addFrench(member: unknown): void {
  if (typeof member !== "object" || member === null) {
    return;
  }
  if ("en" in member) {
    Object.assign(member, { fr: french(member.en) });
    return;
  }
  Object.values(member).forEach((inner) => addFrench(inner));
}

function caseName(entry: RequestCase): string {
  return `${entry.type} ${JSON.stringify(entry.inputs)}`;
}

/** The refused request cases whose code starts with `area`. */
function refusedRequests(area: "Input." | "Preview."): RequestCase[] {
  return sampleRequests().filter((entry) => entry.code?.startsWith(area) === true);
}

function expectedRefusal(entry: RequestCase): JsonObject {
  const input = entry.input === undefined ? {} : { input: entry.input };
  return { thrown: "PreviewError", code: entry.code, ...input };
}

function refusalOfRequest(entry: TypedRefusal): JsonObject {
  const { outcome, texts } = endingOf(() => previewRequest(SAMPLE_CATALOG, entry));
  const held = entry.typed.filter((typed) => texts.some((text) => text.includes(typed)));
  return { name: caseName(entry), outcome, held };
}

describe("Pack SDK previews answers and requests", () => {
  it("Preview of an answer", () => {
    const cases = sampleAnswers();
    const names = cases.map((entry, index) => `answers[${index}] ${entry.type}`);

    const previews = cases.map((entry, index) => ({
      name: names[index],
      outcome: outcomeOf(() =>
        previewAnswer(SAMPLE_CATALOG, {
          type: entry.type,
          language: entry.language,
          inputs: entry.inputs,
          response: bytes(entry.response),
        }),
      ),
    }));

    expect(previews).toStrictEqual(
      cases.map(({ language, refused, lines, fields }, index) => ({
        name: names[index],
        outcome: { returned: { language, refused, lines, fields } },
      })),
    );
  });

  it("Preview of an answer in a second language asked in another spelling", () => {
    const catalog = sampleCatalogWith((sample) => {
      addFrench(sample);
      sample.languages = ["en", "fr"];
    });
    const valid = answerOf("copy-status");

    const outcome = outcomeOf(() =>
      previewAnswer(catalog, {
        type: valid.type,
        language: "FR",
        inputs: valid.inputs,
        response: bytes(valid.response),
      }),
    );

    const lines = [
      { text: "[fr]State: [fr]On the shelf" },
      { text: "[fr]Loan period: 21[fr] days" },
      { text: "[fr]Reservable: [fr]no" },
    ];
    expect(outcome).toStrictEqual({
      returned: { language: "fr", refused: false, lines, fields: valid.fields },
    });
  });

  it("Preview of a request", () => {
    const cases = sampleRequests().filter((entry) => entry.request !== undefined);

    const previews = cases.map((entry) => ({
      name: caseName(entry),
      outcome: outcomeOf(() => previewRequest(SAMPLE_CATALOG, entry)),
    }));

    expect(previews).toStrictEqual(
      cases.map((entry) => ({ name: caseName(entry), outcome: { returned: entry.request } })),
    );
  });

  it("Preview with a refused input", () => {
    const cases: TypedRefusal[] = [
      ...refusedRequests("Input.").map((entry) => ({ ...entry, typed: [] })),
      {
        type: "branch-loans",
        inputs: { branch: "central", most: "zebra-4411" },
        code: "Input.Value",
        input: "most",
        typed: ["zebra-4411"],
      },
      {
        type: "branch-loans",
        inputs: { branch: "central", "zebra-name": "zebra-4411" },
        code: "Input.Unknown",
        typed: ["zebra-name", "zebra-4411"],
      },
    ];

    const refusals = cases.map((entry) => refusalOfRequest(entry));

    expect(refusals).toStrictEqual(
      cases.map((entry) => ({ name: caseName(entry), outcome: expectedRefusal(entry), held: [] })),
    );
  });

  it("Preview of an unknown type is refused", () => {
    const cases = refusedRequests("Preview.");
    const response = bytes(answerOf("branch-loans").response);

    const refusals = cases.map((entry) => ({
      name: caseName(entry),
      outcome: outcomeOf(() =>
        previewAnswer(SAMPLE_CATALOG, {
          type: entry.type,
          language: "en",
          inputs: entry.inputs,
          response,
        }),
      ),
    }));

    expect(refusals).toStrictEqual(
      cases.map((entry) => ({ name: caseName(entry), outcome: expectedRefusal(entry) })),
    );
  });
});
