// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/** The words of a library, by the name of the place that a state takes a text for. */
const SAMPLES: ReadonlyMap<string, string> = new Map([
  ["label", "Title"],
  ["modelValue", "Around the World in Eighty Days"],
  ["hint", "As it is written on the cover"],
  ["hintLead", "For example:"],
  ["hintAfter", "It can be left empty."],
  ["hintLabel", "What to write"],
  ["labelAfter", "(optional)"],
  ["unit", "pages"],
  ["error", "Write at least one letter"],
  ["value", "Old town"],
  ["title", "Loans"],
  ["name", "Bibliothèque"],
  ["note", "Open until eight"],
  ["control", "Renew all"],
  ["text", "The catalogue has not answered yet."],
  ["legend", "Where to collect it"],
  ["group", "Branches"],
  [
    "longName",
    "What the desk should know about the state of this copy, its cover and its pages, when it is lent",
  ],
  ["first", "Old town"],
  ["second", "By post"],
  ["badge", "open now"],
  ["noteLead", "For example:"],
  ["chosen", "Reading room"],
  ["other", "Map room"],
  ["reason", "Ask at the desk"],
  ["message", "The loans could not be read."],
  ["loading", "Reading the loans"],
  ["retry", "Try again"],
  ["brandName", "Town Library"],
  ["item", "Loans"],
  ["navigation", "Sections"],
  ["toggleSidebar", "Toggle sidebar"],
  ["skipToContent", "Skip to content"],
  ["nameOfTheField", "Shelf mark"],
  ["onLoan", "Books on loan: "],
  ["loans", "12"],
  ["backBy", "Due back by "],
  ["returnDay", "Friday"],
  ["atAnyBranch", ", at any branch."],
  ["atlases", "Atlases: "],
  ["atlasCount", "3"],
  ["maps", "Maps: "],
  ["mapCount", "9"],
  ["leftOut", "Only the first shelves are listed."],
  ["branchWords1", "Copies by branch. Old town "],
  ["branchCount1", "4"],
  ["branchWords2", ", Harbour "],
  ["branchCount2", "2"],
  ["branchWords3", ", Station "],
  ["branchCount3", "7"],
  ["branchWords4", ", North gate "],
  ["branchCount4", "1"],
  ["branchWords5", ", Mill lane "],
  ["branchCount5", "5"],
  ["branchWords6", ", Orchard "],
  ["branchCount6", "3"],
  ["branchWords7", ", Riverside "],
  ["branchCount7", "8"],
  ["branchWords8", ", Hill school "],
  ["branchCount8", "6"],
  ["shelfMark", "Shelf mark: "],
  ["longMark", "9f2c4e8a1b7d3f60a5c8e2d4b6f901837a2c4e6b8d0f1a3c5e7b9d2f4a6c8e01"],
  ["lastReader", "Last reader: "],
  ["noReader", "not available"],
  ["noDay", "not set"],
  ["arabicOnLoan", "الكتب المعارة: "],
  ["arabicInTheBranch", " في الفرع"],
  ["arabicReader", "قارئ 7"],
  ["readerLoans", ", 3 loans"],
  ["nameOfLoans", "Books on loan"],
  ["nameOfBranch", "Branch"],
  ["branchOfTheReader", "Old town"],
  ["nameOfTheDay", "Due back by"],
  ["longFieldName", "Books that this reader still has out"],
  ["nameOfReader", "Last reader"],
  ["nameOfMark", "Shelf mark"],
  [
    "longText",
    [
      "The library opens at nine and closes at eight.",
      "A loan lasts three weeks.",
      "It can be renewed twice, at the desk or from home.",
      "A book that another reader waits for is not renewed.",
      "Atlases and maps are read in the map room.",
      "Newspapers of the last month are on the racks.",
      "Older ones are asked for at the desk.",
      "The reading room is on the first floor.",
      "Bags are left in the lockers by the door.",
      "A card is needed to take books home.",
      "It is free for anyone who lives in the town.",
      "Returns are taken at any branch, also when the book was taken at another one, and at night in the box beside the door.",
    ].join("\n"),
  ],
]);

/** Where the same place asks for other words: by part, or by one of its states. */
const OF_A_PART: ReadonlyMap<string, ReadonlyMap<string, string>> = new Map([
  ["AppButton", new Map([["label", "Renew"]])],
  ["AppFrame, its tooltip", new Map([["label", "Loans"]])],
  ["AppNotice", new Map([["title", "Still looking"]])],
  [
    "AppNotice, of something wrong",
    new Map([
      [
        "text",
        "The loan could not be renewed, since another reader waits for this copy. Bring it back to any " +
          "branch by the day on the slip, or ask at the desk whether a second copy is on its way.",
      ],
    ]),
  ],
  [
    "FieldGrid",
    new Map([
      ["legend", "The branch where the reader will collect the book"],
      ["group", "Shelf mark"],
      ["hint", "As it is written on the cover, in the language of the book"],
    ]),
  ],
  ["FieldRow", new Map([["label", "Branch"]])],
  ["RadioList", new Map([["noteLead", "Today:"]])],
  ["SelectField", new Map([["label", "Room"]])],
  ["StatusBadge", new Map([["label", "on loan"]])],
  [
    "TextInput, with a unit",
    new Map([
      ["label", "Length"],
      ["modelValue", "320"],
    ]),
  ],
]);

/** The words of one state, by the name of their place; a place with no sample shows its name. */
export const samplesOf =
  (part: string, state: string): ((place: string) => string) =>
  (place) =>
    OF_A_PART.get(`${part}, ${state}`)?.get(place) ??
    OF_A_PART.get(part)?.get(place) ??
    SAMPLES.get(place) ??
    place;
