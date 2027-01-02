// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirement "Same verdict in the SDK and the app", for the members that only `catalog_schema` 3 has: the
// `help` of a kind and of an input, and the `units` of an amount. The SDK accepts and refuses what the native
// tests of the catalog format do, with the same code and place, and an accepted member changes no answer and
// no request.

import { describe, expect, it } from "vite-plus/test";

import { previewAnswer, previewRequest } from "../src/index.ts";
import {
  arrayValue,
  bytes,
  objectValue,
  outcomeOf,
  sampleAnswers,
  sampleCatalogWith,
  sampleRequests,
  type JsonObject,
} from "./sample_previews.ts";

type Edit = (catalog: JsonObject) => void;

/** A change of the sample catalog in `schema`, and the code and the place of its refusal; none when it is accepted. */
interface VerdictCase {
  readonly name: string;
  readonly schema: 1 | 2 | 3;
  readonly edit: Edit;
  readonly refusal?: readonly [code: string, at: string];
}

/** The places of the three members. */
const HELP_OF_A_KIND = "/kinds/branch/help";
const HELP_OF_AN_INPUT = "/types/0/inputs/3/help";
const UNITS = "/types/0/inputs/3/units";

const BUNDLES = { of: "branch", name: { en: "bundles" } };
const SHEETS = { name: { en: "sheets" } };

const LOANS_OF_CENTRAL = { type: "branch-loans", inputs: { branch: "central" } };

/** The inputs of the first question type, `branch-loans`. */
function loansInputs(catalog: JsonObject): unknown[] {
  return arrayValue(objectValue(arrayValue(catalog.types)[0]).inputs);
}

/** The input `copies`, that `catalogOfSchema` adds. */
function copies(catalog: JsonObject): JsonObject {
  return objectValue(loansInputs(catalog)[3]);
}

function helpTheKind(catalog: JsonObject, help: unknown): void {
  objectValue(objectValue(catalog.kinds).branch).help = help;
}

function helpTheInput(catalog: JsonObject, help: unknown): void {
  copies(catalog).help = help;
}

function giveUnits(catalog: JsonObject, units: unknown): void {
  copies(catalog).units = units;
}

/** Gives the units bundles, of the kind `branch`, and sheets for the rest; the first one changed by `change`. */
function changeBundles(change: JsonObject): Edit {
  return (catalog) => giveUnits(catalog, [{ ...BUNDLES, ...change }, SHEETS]);
}

/** The sample catalog in `schema`, changed by `edit`. Its first type also takes `item`, a choice, and `copies`,
 * an amount that counts it but in schema 1, which has no `counts`. */
function catalogOfSchema(schema: 1 | 2 | 3, edit: Edit): Uint8Array {
  return sampleCatalogWith((catalog) => {
    const optional = { required: false, description: { en: "Narrows the answer" } };
    catalog.catalog_schema = schema;
    loansInputs(catalog).push(
      { ...optional, name: "item", kind: "branch", send: { in: "query", name: "item" } },
      { ...optional, name: "copies", kind: "amount", send: { in: "query", name: "copies" } },
    );
    if (schema > 1) {
      copies(catalog).counts = "item";
    }
    edit(catalog);
  });
}

/** Each member in each schema: only schema 3 has them. */
function membersInEachSchema(): VerdictCase[] {
  const members: readonly (readonly [string, Edit])[] = [
    [HELP_OF_A_KIND, (catalog) => helpTheKind(catalog, { en: "The name over the door." })],
    [HELP_OF_AN_INPUT, (catalog) => helpTheInput(catalog, { en: "A whole number." })],
    [UNITS, changeBundles({})],
  ];
  return members.flatMap(([at, edit]): VerdictCase[] => [
    { name: `${at} in schema 1`, schema: 1, edit, refusal: ["Catalog.Shape", at] },
    { name: `${at} in schema 2`, schema: 2, edit, refusal: ["Catalog.Shape", at] },
    { name: `${at} in schema 3`, schema: 3, edit },
  ]);
}

/** Each fault of the help that `give` writes at `at`, and the longest one there can be. */
function helpCases(at: string, give: (catalog: JsonObject, help: unknown) => void): VerdictCase[] {
  const faults = [
    "",
    "100",
    "The name\nover it.",
    "The na\u{200D}me.",
    "The name {",
    "a".repeat(201),
  ];
  return [
    ...faults.map((text): VerdictCase => ({
      name: `${at} ${JSON.stringify(text)}`,
      schema: 3,
      edit: (catalog) => give(catalog, { en: text }),
      refusal: ["Catalog.Text", `${at}/en`],
    })),
    {
      name: `${at} in no language`,
      schema: 3,
      edit: (catalog) => give(catalog, {}),
      refusal: ["Catalog.Language", at],
    },
    {
      name: `${at} of 200 letters`,
      schema: 3,
      edit: (catalog) => give(catalog, { en: "é".repeat(200) }),
    },
  ];
}

/** Names of a unit that are empty, have no letter, hide a character, are too long or would blur the number
 * they are beside: `000 sheets` beside `1` reads as `1 000 sheets`. */
const REFUSED_NAMES = [
  "",
  "100",
  "bun\u{200D}dles",
  "a".repeat(41),
  "000 sheets",
  ",000 sheets",
  ".5 sheets",
  "²x",
  "\u{216B} sheets",
  " sheets",
  "sheets ",
  "\u{301}sheets",
];

const ACCEPTED_NAMES = ["é".repeat(40), "sheets", "loose sheets", "µm", "Blätter", "冊"];

/** Each fault of a list of units, and the names there can be. */
function unitsCases(): VerdictCase[] {
  const faults: readonly (readonly [string, Edit, string, string])[] = [
    ["no entry", (catalog) => giveUnits(catalog, []), "Catalog.Shape", UNITS],
    [
      "an input that counts nothing",
      (catalog) => {
        giveUnits(catalog, [SHEETS]);
        delete copies(catalog).counts;
      },
      "Catalog.Shape",
      UNITS,
    ],
    [
      "an entry for anything before another",
      (catalog) => giveUnits(catalog, [SHEETS, BUNDLES]),
      "Catalog.Shape",
      `${UNITS}/0`,
    ],
    [
      "an unknown kind",
      changeBundles({ of: "nothing-like-it" }),
      "Catalog.Reference",
      `${UNITS}/0/of`,
    ],
    ["a name in no language", changeBundles({ name: {} }), "Catalog.Language", `${UNITS}/0/name`],
    ...REFUSED_NAMES.map(
      (name) =>
        [
          `the name ${JSON.stringify(name)}`,
          changeBundles({ name: { en: name } }),
          "Catalog.Text",
          `${UNITS}/0/name/en`,
        ] as const,
    ),
  ];
  return [
    ...faults.map(([name, edit, code, at]): VerdictCase => ({
      name,
      schema: 3,
      edit,
      refusal: [code, at],
    })),
    ...ACCEPTED_NAMES.map((name): VerdictCase => ({
      name: `the name ${JSON.stringify(name)}`,
      schema: 3,
      edit: changeBundles({ name: { en: name } }),
    })),
  ];
}

/** What the SDK says of the catalog of each case. */
function verdictsOf(cases: readonly VerdictCase[]): JsonObject {
  return Object.fromEntries(
    cases.map(({ name, schema, edit }) => [
      name,
      outcomeOf(() => previewRequest(catalogOfSchema(schema, edit), LOANS_OF_CENTRAL)),
    ]),
  );
}

function expectedVerdicts(cases: readonly VerdictCase[]): JsonObject {
  return Object.fromEntries(
    cases.map(({ name, refusal }) => [
      name,
      refusal === undefined
        ? { returned: "/v1/branches/central/loans" }
        : { thrown: "PreviewError", code: refusal[0], at: refusal[1] },
    ]),
  );
}

describe("Same verdict in the SDK and the app", () => {
  it("Members of schema 3 in both", () => {
    const cases = [
      ...membersInEachSchema(),
      ...helpCases(HELP_OF_A_KIND, helpTheKind),
      ...helpCases(HELP_OF_AN_INPUT, helpTheInput),
      ...unitsCases(),
    ];
    const withEachMember = catalogOfSchema(3, (catalog) => {
      helpTheKind(catalog, { en: "The name over the door." });
      helpTheInput(catalog, { en: "A whole number." });
      giveUnits(catalog, [BUNDLES, SHEETS]);
    });
    const answers = sampleAnswers();
    const requests = sampleRequests().filter(({ request }) => request !== undefined);
    const copiesOfAnItem = { branch: "central", item: "north", copies: "12" };

    expect({
      verdicts: verdictsOf(cases),
      answers: answers.map(({ response, ...request }) =>
        outcomeOf(() => previewAnswer(withEachMember, { ...request, response: bytes(response) })),
      ),
      requests: requests.map(({ type, inputs }) =>
        outcomeOf(() => previewRequest(withEachMember, { type, inputs })),
      ),
      requestOfAnAmount: outcomeOf(() =>
        previewRequest(withEachMember, { type: "branch-loans", inputs: copiesOfAnItem }),
      ),
    }).toStrictEqual({
      verdicts: expectedVerdicts(cases),
      answers: answers.map(({ language, refused, lines, fields }) => ({
        returned: { language, refused, lines, fields },
      })),
      requests: requests.map(({ request }) => ({ returned: request })),
      requestOfAnAmount: { returned: "/v1/branches/central/loans?item=north&copies=12" },
    });
  });
});
