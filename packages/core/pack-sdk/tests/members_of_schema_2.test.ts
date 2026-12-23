// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirement "Same verdict in the SDK and the app" (pack-authoring), for the members that only
// `catalog_schema` 2 has: `label`, `when_left_out`, `counts` and `by_order`. The SDK accepts and refuses
// what the native tests of the catalog format do, with the same code and place, and an accepted member
// changes no answer and no request.

import { describe, expect, it } from "vite-plus/test";

import { previewAnswer, previewRequest } from "../src/index.ts";
import {
  arrayValue,
  bytes,
  objectValue,
  outcomeOf,
  sampleAnswers,
  sampleCatalogWith,
  type JsonObject,
} from "./sample_previews.ts";

type Edit = (catalog: JsonObject) => void;

/** A change of the sample catalog, and the code and the place of its refusal; none when it is accepted. */
type VerdictCase = readonly [
  name: string,
  edit: Edit,
  refusal?: readonly [code: string, at: string],
];

const LOANS_OF_CENTRAL = { type: "branch-loans", inputs: { branch: "central" } };

/** The first question type, `branch-loans`. */
function loans(catalog: JsonObject): JsonObject {
  return objectValue(arrayValue(catalog.types)[0]);
}

function loansInput(catalog: JsonObject, index: number): JsonObject {
  return objectValue(arrayValue(loans(catalog).inputs)[index]);
}

/** The values of the block `block` of the answer or the refusal rule `holder`. */
function valuesOf(holder: JsonObject, block: number): JsonObject {
  return objectValue(objectValue(arrayValue(holder.answer)[block]).values);
}

function labelReader(catalog: JsonObject, label: unknown): void {
  objectValue(valuesOf(loans(catalog), 0).reader).label = label;
}

function labelPenalty(catalog: JsonObject): void {
  objectValue(valuesOf(loans(catalog), 2).penalty).label = { en: "Penalty to pay" };
}

function labelFourValues(catalog: JsonObject): void {
  const rule = objectValue(arrayValue(loans(catalog).refusals)[0]);
  labelReader(catalog, { en: "Name of the reader" });
  objectValue(valuesOf(loans(catalog), 1).due).label = { en: "Day to return it" };
  labelPenalty(catalog);
  objectValue(valuesOf(rule, 0).balance).label = { en: "Balance" };
}

function labelInsideTheGroup(catalog: JsonObject): void {
  const penalty = objectValue(valuesOf(loans(catalog), 2).penalty);
  objectValue(objectValue(penalty.values).since).label = { en: "First day of the penalty" };
}

/** Labels the reader and leaves as words only 1,048,576 characters of keywords, the most there can be. */
function labelBesideTheMostWords(catalog: JsonObject): void {
  const keywords = { en: Array<string>(512).fill("a".repeat(512)) };
  const type = loans(catalog);
  type.keywords = keywords;
  catalog.types = [type];
  catalog.scopes = ["coast", "hills", "river"].map((id) => ({
    id,
    title: { en: "A part" },
    keywords,
  }));
  delete objectValue(objectValue(catalog.kinds).branch).aliases;
  labelReader(catalog, { en: "Reader" });
}

function sayWithoutMost(catalog: JsonObject, text: unknown): void {
  loansInput(catalog, 1).when_left_out = text;
}

/** Adds the optional inputs `item`, a choice, and `copies` and `limit`, which take numbers. */
function addAmounts(catalog: JsonObject): void {
  const added = [
    ["item", "branch"],
    ["copies", "amount"],
    ["limit", "amount"],
  ].map(([name, kind]) => ({
    name,
    kind,
    required: false,
    description: { en: "Narrows the answer" },
    send: { in: "query", name },
  }));
  const type = loans(catalog);
  type.inputs = [...arrayValue(type.inputs), ...added];
}

/** Makes the input `index` count `counted`. Of those added, `item` is 2, `copies` 3 and `limit` 4. */
function count(catalog: JsonObject, index: number, counted: string): void {
  loansInput(catalog, index).counts = counted;
}

function takeAList(catalog: JsonObject, index: number): void {
  loansInput(catalog, index).max_items = 3;
}

/** Compares what the SDK says of the sample catalog in `schema`, changed by each edit. */
function expectVerdicts(schema: 1 | 2, cases: readonly VerdictCase[]): void {
  const verdicts = cases.map(([name, edit]) => {
    const catalog = sampleCatalogWith((sample) => {
      sample.catalog_schema = schema;
      edit(sample);
    });
    return { name, outcome: outcomeOf(() => previewRequest(catalog, LOANS_OF_CENTRAL)) };
  });

  expect(verdicts).toStrictEqual(
    cases.map(([name, , refusal]) => ({
      name,
      outcome:
        refusal === undefined
          ? { returned: "/v1/branches/central/loans" }
          : { thrown: "PreviewError", code: refusal[0], at: refusal[1] },
    })),
  );
}

/** The refusal of `text`, one that is not safe or is too long, as the text that `say` writes at `at`. */
function refusedText(say: (catalog: JsonObject, text: unknown) => void, at: string) {
  return (text: string): VerdictCase => [
    `text ${JSON.stringify(text)}`,
    (catalog) => say(catalog, { en: text }),
    ["Catalog.Text", `${at}/en`],
  ];
}

describe("Same verdict in the SDK and the app", () => {
  it("Label of a value", () => {
    const at = "/types/0/answer/0/values/reader/label";
    const unsafeTexts = ["", "...", "100", "Op\u{200D}en", "Open\nnow", "Open{", "a".repeat(101)];

    expectVerdicts(2, [
      ["four labels", labelFourValues],
      ["beside the most words", labelBesideTheMostWords],
      ["100 letters", (catalog) => labelReader(catalog, { en: "é".repeat(100) })],
      ...unsafeTexts.map(refusedText(labelReader, at)),
      ["no language", (catalog) => labelReader(catalog, {}), ["Catalog.Language", at]],
      [
        "another language",
        (catalog) => labelReader(catalog, { en: "Reader", fr: "Lecteur" }),
        ["Catalog.Language", at],
      ],
      [
        "inside a group",
        labelInsideTheGroup,
        ["Catalog.Shape", "/types/0/answer/2/values/penalty/values/since/label"],
      ],
    ]);
    expectVerdicts(1, [
      [
        "label in schema 1",
        (catalog) => labelReader(catalog, { en: "Reader" }),
        ["Catalog.Shape", at],
      ],
      [
        "label of a group in schema 1",
        labelPenalty,
        ["Catalog.Shape", "/types/0/answer/2/values/penalty/label"],
      ],
    ]);
  });

  it("Labels change no line of an answer", () => {
    const catalog = sampleCatalogWith((sample) => {
      sample.catalog_schema = 2;
      labelFourValues(sample);
    });
    const cases = sampleAnswers();

    const answers = cases.map(({ response, ...request }) =>
      outcomeOf(() => previewAnswer(catalog, { ...request, response: bytes(response) })),
    );

    expect(answers).toStrictEqual(
      cases.map(({ language, refused, lines, fields }) => ({
        returned: { language, refused, lines, fields },
      })),
    );
  });

  it("What is taken when an input is left out", () => {
    const at = "/types/0/inputs/1/when_left_out";
    const anyBalance = { en: "Loans of any balance" };

    expectVerdicts(2, [
      ["text of an optional input", (catalog) => sayWithoutMost(catalog, anyBalance)],
      ["200 letters", (catalog) => sayWithoutMost(catalog, { en: "é".repeat(200) })],
      ...["", "...", "100", "a".repeat(201)].map(refusedText(sayWithoutMost, at)),
      [
        "another language",
        (catalog) => sayWithoutMost(catalog, { fr: "Tous les emprunts" }),
        ["Catalog.Language", at],
      ],
      [
        "text of a required input",
        (catalog) => {
          loansInput(catalog, 0).when_left_out = anyBalance;
        },
        ["Catalog.Shape", "/types/0/inputs/0/when_left_out"],
      ],
    ]);
    expectVerdicts(1, [
      ["text in schema 1", (catalog) => sayWithoutMost(catalog, anyBalance), ["Catalog.Shape", at]],
    ]);
  });

  it("What an amount counts", () => {
    const amounts =
      (edit: Edit): Edit =>
      (catalog) => {
        addAmounts(catalog);
        edit(catalog);
      };
    const refusedCount = (
      name: string,
      index: number,
      edit: Edit,
      code = "Catalog.Input",
    ): VerdictCase => [name, amounts(edit), [code, `/types/0/inputs/${index}/counts`]];

    expectVerdicts(2, [
      ["copies of an item", amounts((catalog) => count(catalog, 3, "item"))],
      refusedCount("copies of copies", 3, (catalog) => count(catalog, 3, "copies")),
      refusedCount("copies of a later amount", 3, (catalog) => count(catalog, 3, "limit")),
      refusedCount("copies of a list", 3, (catalog) => {
        takeAList(catalog, 2);
        count(catalog, 3, "item");
      }),
      refusedCount("an item counted twice", 4, (catalog) => {
        count(catalog, 3, "item");
        count(catalog, 4, "item");
      }),
      refusedCount("an item of copies", 2, (catalog) => count(catalog, 2, "copies")),
      refusedCount("a list of copies", 3, (catalog) => {
        takeAList(catalog, 3);
        count(catalog, 3, "item");
      }),
      refusedCount(
        "copies of an unknown input",
        3,
        (catalog) => count(catalog, 3, "shelf"),
        "Catalog.Reference",
      ),
      refusedCount("a required amount of an optional item", 3, (catalog) => {
        count(catalog, 3, "item");
        loansInput(catalog, 3).required = true;
      }),
    ]);
    expectVerdicts(1, [
      refusedCount(
        "counts in schema 1",
        3,
        (catalog) => count(catalog, 3, "item"),
        "Catalog.Shape",
      ),
    ]);
  });

  it("Inputs that the order fills", () => {
    const at = "/types/0/by_order";
    const order =
      (...names: readonly string[]): Edit =>
      (catalog) => {
        loans(catalog).by_order = names;
      };

    expectVerdicts(2, [
      ["two inputs", order("branch", "most")],
      ["an unknown input", order("branch", "third"), ["Catalog.Reference", `${at}/1`]],
      ["an input twice", order("branch", "branch"), ["Catalog.Id", `${at}/1`]],
      ["one input", order("branch"), ["Catalog.Shape", at]],
      ["no input", order(), ["Catalog.Shape", at]],
      ["a name out of place", order("most", "branch"), ["Catalog.Input", `${at}/1`]],
      [
        "an input that needs its mark",
        (catalog) => {
          order("branch", "most")(catalog);
          loansInput(catalog, 0).only_marked = true;
        },
        ["Catalog.Input", `${at}/0`],
      ],
      [
        "an amount of another input",
        (catalog) => {
          order("branch", "most")(catalog);
          count(catalog, 1, "branch");
        },
        ["Catalog.Input", `${at}/1`],
      ],
      [
        "a list",
        (catalog) => {
          addAmounts(catalog);
          takeAList(catalog, 2);
          order("branch", "item")(catalog);
        },
        ["Catalog.Input", `${at}/1`],
      ],
    ]);
    expectVerdicts(1, [["order in schema 1", order("branch", "most"), ["Catalog.Shape", at]]]);
  });
});
