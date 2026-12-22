// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirement "Arguments of a preview" (pack-authoring): an argument of another type is a `TypeError`
// whose text starts with the name of the argument and holds no value, a lone surrogate is refused and never becomes another
// value, and faults are judged in the order arguments, catalog, type and inputs, response.

import { describe, expect, it } from "vite-plus/test";

import { previewAnswer, previewRequest } from "../src/index.ts";
import {
  acceptedRequest,
  answerOf,
  bytes,
  endingOf,
  objectValue,
  outcomeOf,
  SAMPLE_CATALOG_TEXT,
  sampleCatalogWith,
  type JsonObject,
} from "./sample_previews.ts";

const SAMPLE_CATALOG = bytes(SAMPLE_CATALOG_TEXT);

/** Words that stand for what a user typed. */
const TYPED = "zebra-4411";

/** One argument changed: the change, how the text starts and what the text may not hold. */
interface WrongArgument {
  readonly change: string;
  readonly arguments: JsonObject;
  readonly start: RegExp;
  readonly typed: readonly string[];
  /** A request preview does not take the argument. */
  readonly answerOnly?: true;
}

const WRONG_ARGUMENTS: readonly WrongArgument[] = [
  {
    change: "catalog as a text",
    arguments: { catalog: TYPED },
    start: /^catalog\b/,
    typed: [TYPED],
  },
  { change: "type as 5", arguments: { type: 5 }, start: /^type\b/, typed: ["5"] },
  {
    change: "inputs as a Map",
    arguments: { inputs: new Map([["branch", TYPED]]) },
    start: /^inputs\b/,
    typed: [TYPED],
  },
  {
    change: "inputs as a list",
    arguments: { inputs: ["branch", TYPED] },
    start: /^inputs\b/,
    typed: [TYPED],
  },
  { change: "inputs as null", arguments: { inputs: null }, start: /^inputs\b/, typed: [] },
  {
    change: "inputs as undefined",
    arguments: { inputs: undefined },
    start: /^inputs\b/,
    typed: [],
  },
  {
    change: "inputs that inherit from another object",
    arguments: { inputs: Object.create({ branch: TYPED }) },
    start: /^inputs\b/,
    typed: [TYPED],
  },
  {
    change: "value of an input as 5",
    arguments: { inputs: { branch: 5, most: "10.00" } },
    start: /^inputs\b/,
    typed: ["5", "branch"],
  },
  {
    change: "response as a text",
    arguments: { response: TYPED },
    start: /^response\b/,
    typed: [TYPED],
    answerOnly: true,
  },
  {
    change: "language as null",
    arguments: { language: null },
    start: /^language\b/,
    typed: [],
    answerOnly: true,
  },
];

/** A copy of `whole` that says of itself that it holds only `length` bytes. */
function withOwnLength(whole: Uint8Array, length: number): Uint8Array {
  return Object.defineProperty(new Uint8Array(whole), "length", { value: length });
}

/** The valid arguments of both previews of `branch-loans`, with those of `changed` in their place. */
function argumentsWith(changed: JsonObject): { request: unknown[]; answer: unknown[] } {
  const valid = answerOf("branch-loans");
  const { catalog, type, language, inputs, response } = {
    catalog: SAMPLE_CATALOG,
    type: valid.type,
    language: valid.language,
    inputs: valid.inputs,
    response: bytes(valid.response),
    ...changed,
  };
  return {
    request: [catalog, { type, inputs }],
    answer: [catalog, { type, language, inputs, response }],
  };
}

/** How a preview ended, called through `Reflect.apply`, as plain JS would. */
function endingWith(
  preview: typeof previewAnswer | typeof previewRequest,
  given: unknown[],
  wrong: WrongArgument,
): JsonObject {
  const { outcome, message } = endingOf((): unknown => Reflect.apply(preview, undefined, given));
  if (!("thrown" in outcome)) {
    return outcome;
  }
  return {
    ...outcome,
    startsWithArgument: wrong.start.test(message),
    held: wrong.typed.filter((typed) => message.includes(typed)),
  };
}

describe("Arguments of a preview", () => {
  it("Argument of another type is a type error", () => {
    const previews = WRONG_ARGUMENTS.flatMap((wrong) => {
      const given = argumentsWith(wrong.arguments);
      const answer = {
        name: `answer, ${wrong.change}`,
        ending: endingWith(previewAnswer, given.answer, wrong),
      };
      if (wrong.answerOnly) {
        return [answer];
      }
      const request = {
        name: `request, ${wrong.change}`,
        ending: endingWith(previewRequest, given.request, wrong),
      };
      return [answer, request];
    });

    const refused = { thrown: "TypeError", startsWithArgument: true, held: [] };
    expect(previews).toStrictEqual(
      WRONG_ARGUMENTS.flatMap((wrong) => {
        const answer = { name: `answer, ${wrong.change}`, ending: refused };
        const request = { name: `request, ${wrong.change}`, ending: refused };
        return wrong.answerOnly ? [answer] : [answer, request];
      }),
    );
  });

  it("Inputs with a null prototype are read as any plain object", () => {
    const request = acceptedRequest();
    const answer = answerOf("branch-loans");
    const requestInputs: unknown = Object.assign(Object.create(null), request.inputs);
    const answerInputs: unknown = Object.assign(Object.create(null), answer.inputs);
    const givenRequest: unknown[] = [SAMPLE_CATALOG, { type: request.type, inputs: requestInputs }];
    const givenAnswer: unknown[] = [
      SAMPLE_CATALOG,
      {
        type: answer.type,
        language: answer.language,
        inputs: answerInputs,
        response: bytes(answer.response),
      },
    ];

    const previews = {
      request: outcomeOf((): unknown => Reflect.apply(previewRequest, undefined, givenRequest)),
      answer: outcomeOf((): unknown => Reflect.apply(previewAnswer, undefined, givenAnswer)),
    };

    const { language, refused, lines, fields } = answer;
    expect(previews).toStrictEqual({
      request: { returned: request.request },
      answer: { returned: { language, refused, lines, fields } },
    });
  });

  it("Value with a lone surrogate is refused", () => {
    const catalog = sampleCatalogWith((sample) => {
      objectValue(objectValue(sample.kinds).copy).pattern = "[^/]+";
    });
    const valid = answerOf("copy-status");
    const lone = "QA76\u{D800}";

    const endings = {
      request: outcomeOf(() =>
        previewRequest(catalog, { type: "copy-status", inputs: { copy: lone } }),
      ),
      requestWithUndeclaredName: outcomeOf(() =>
        previewRequest(catalog, { type: "copy-status", inputs: { copy: lone, colour: "green" } }),
      ),
      answer: outcomeOf(() =>
        previewAnswer(catalog, {
          type: "copy-status",
          language: valid.language,
          inputs: { copy: lone },
          response: bytes(valid.response),
        }),
      ),
      requestWithSurrogatePair: outcomeOf(() =>
        previewRequest(catalog, { type: "copy-status", inputs: { copy: "QA76\u{1F4D6}" } }),
      ),
    };

    const valueRefused = { thrown: "PreviewError", code: "Input.Value", input: "copy" };
    expect(endings).toStrictEqual({
      request: valueRefused,
      requestWithUndeclaredName: { thrown: "PreviewError", code: "Input.Unknown" },
      answer: valueRefused,
      requestWithSurrogatePair: { returned: "/v1/copies?code=QA76%F0%9F%93%96" },
    });
  });

  it("First fault of a preview", () => {
    // 100,001 JSON values: the object, the array and its 99,999 members.
    const response = bytes(JSON.stringify({ loans: Array<number>(99_999).fill(0) }));
    const emptyCatalog = bytes("{}");
    const preview = {
      type: "branch-loans",
      language: "en",
      inputs: { branch: "central", most: "n/a" },
      response,
    };
    const withoutLanguage: unknown[] = [emptyCatalog, { ...preview, language: null }];

    const { at: _at, ...wrongCatalog } = outcomeOf(() => previewAnswer(emptyCatalog, preview));
    const endings = {
      wrongValue: outcomeOf(() => previewAnswer(SAMPLE_CATALOG, preview)),
      wrongCatalog,
      wrongArgument: outcomeOf((): unknown =>
        Reflect.apply(previewAnswer, undefined, withoutLanguage),
      ),
      longResponse: outcomeOf(() =>
        previewAnswer(SAMPLE_CATALOG, { ...preview, inputs: { branch: "central", most: "5" } }),
      ),
    };

    expect(endings).toStrictEqual({
      wrongValue: { thrown: "PreviewError", code: "Input.Value", input: "most" },
      wrongCatalog: { thrown: "PreviewError", code: "Catalog.Shape" },
      wrongArgument: { thrown: "TypeError" },
      longResponse: { thrown: "PreviewError", code: "Preview.Limit" },
    });
  });

  it("Bytes with a length of their own", () => {
    const valid = answerOf("branch-loans");
    const request = acceptedRequest();
    const response = bytes(valid.response);
    const preview = {
      type: valid.type,
      language: valid.language,
      inputs: valid.inputs,
      response,
    };
    const catalog = withOwnLength(SAMPLE_CATALOG, 1);

    const previews = {
      shortCatalog: outcomeOf(() => previewAnswer(catalog, preview)),
      afterShortCatalog: outcomeOf(() => previewAnswer(SAMPLE_CATALOG, preview)),
      shortResponse: outcomeOf(() =>
        previewAnswer(SAMPLE_CATALOG, { ...preview, response: withOwnLength(response, 1) }),
      ),
      afterShortResponse: outcomeOf(() => previewAnswer(SAMPLE_CATALOG, preview)),
      requestWithShortCatalog: outcomeOf(() => previewRequest(catalog, request)),
    };

    const { language, refused, lines, fields } = valid;
    const answered = { returned: { language, refused, lines, fields } };
    expect(previews).toStrictEqual({
      shortCatalog: answered,
      afterShortCatalog: answered,
      shortResponse: answered,
      afterShortResponse: answered,
      requestWithShortCatalog: { returned: request.request },
    });
  });
});
