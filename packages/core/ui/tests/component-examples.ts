// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Every component of the package, in each of its states: what is drawn, with the texts it is given. A state
// asks for each one by the name of its place.
import { type Component, type FunctionalComponent, h, type VNodeChild } from "vue";

import { ICON_SHAPES, type IconName } from "../src/atoms/icon-shapes.ts";
import NamedValue from "../src/atoms/named-value.vue";
import AppSidebar from "../src/frame/app-sidebar.vue";
import SidebarTooltip from "../src/frame/sidebar-tooltip.vue";
import {
  AppButton,
  AppFrame,
  AppIcon,
  AppNotice,
  FieldGrid,
  FieldRow,
  FieldsBlock,
  type FrameTexts,
  type NoticeTone,
  RadioList,
  ScreenHeader,
  SelectField,
  type SelectOption,
  type ShownField,
  StatusBadge,
  TableBlock,
  type TableColumn,
  type TableOrder,
  type TableTotal,
  TextArea,
  TextBlock,
  TextInput,
  type TextLine,
  type TextPiece,
  type ValueForm,
} from "../src/index.ts";
import LoadNoticeView from "../src/molecules/load-notice-view.vue";
import PageFoot from "../src/molecules/page-foot.vue";
import SelectFieldView from "../src/molecules/select-field-view.vue";
import { LONG_BLOCK_LINES, LONG_FIELD_STATES, LONG_ROW_STATES } from "./long-text-examples.ts";

export type Text = (place: string) => string;

/** A component, with what a state gives it. */
export interface Drawing {
  readonly component: Component;
  readonly props: Record<string, unknown>;
  readonly slots?: Readonly<Record<string, () => VNodeChild>>;
}

export interface ComponentState {
  readonly name: string;
  readonly drawing: (text: Text) => Drawing;
  /** The width of the window that it is drawn for, in px, when it depends on it. */
  readonly windowWidth?: number;
  /** True for a state that takes the whole line of the page of parts. */
  readonly wide?: boolean;
}

export interface ComponentExample {
  readonly component: string;
  readonly states: readonly ComponentState[];
  /**
   * The places of the texts that need not be on the screen: what only names something, and what is in
   * a row that a long table may not draw.
   */
  readonly namesOnly?: readonly string[];
}

const state = (
  name: string,
  component: Component,
  props: (text: Text) => Record<string, unknown>,
): ComponentState => ({ name, drawing: (text) => ({ component, props: props(text) }) });

const isIconName = (name: string): name is IconName => Object.hasOwn(ICON_SHAPES, name);

export const ICON_NAMES: readonly IconName[] = Object.keys(ICON_SHAPES).filter(isIconName);

const button = (name: string, rest: Record<string, unknown>): ComponentState =>
  state(name, AppButton, (text) => ({ label: text("label"), ...rest }));

const field = (
  component: Component,
  name: string,
  places: readonly (
    | "modelValue"
    | "labelAfter"
    | "unit"
    | "hint"
    | "hintLead"
    | "hintAfter"
    | "hintLabel"
    | "error"
  )[],
  rest: Record<string, unknown> = {},
): ComponentState =>
  state(name, component, (text) => ({
    modelValue: "",
    label: text("label"),
    ...Object.fromEntries(places.map((place) => [place, text(place)])),
    ...rest,
  }));

/** The states that a field of one line and one of many lines have alike. */
const fieldStates = (component: Component): ComponentState[] => [
  field(component, "empty", []),
  field(component, "filled", ["modelValue"]),
  field(component, "with a hint", ["modelValue", "hint"]),
  field(component, "with words before its hint", ["modelValue", "hint", "hintLead"]),
  field(component, "with an error", ["modelValue", "error"]),
  field(component, "with a hint and an error", ["modelValue", "hint", "error"]),
  field(component, "disabled", ["modelValue", "hint"], { disabled: true }),
];

/** More lines than a text area shows at once. */
const LONG_TEXT = [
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
  "Returns are taken at any branch.",
].join("\n");

/** The page has no words for this place, and shows its own long text; a rule gives the one it wants. */
const longTextArea: ComponentState = state("with a long text", TextArea, (text) => {
  const given = text("longText");
  return { modelValue: given === "longText" ? LONG_TEXT : given, label: text("label") };
});

/** What an app puts in the place of a text to mark a name of data in it: the name alone is given. */
const sentenceWithName = (name: string) => (): VNodeChild => [
  "The shelf “",
  h("bdi", { lang: "fr" }, name),
  "” is full.",
];

const errorWithName: ComponentState = {
  name: "with a name inside its error",
  drawing: (text) => {
    const [modelValue, label] = [text("modelValue"), text("label")];
    const props = { modelValue, label, error: "A shelf is full." };
    const slots = { error: sentenceWithName(text("name")) };
    return { component: TextInput, props, slots };
  },
};

const hintWithName: ComponentState = {
  name: "with a name inside its hint, one press away",
  drawing: (text) => {
    const [modelValue, label] = [text("modelValue"), text("label")];
    const props = { modelValue, label, hint: "A shelf is full.", hintLabel: text("hintLabel") };
    const slots = { hint: sentenceWithName(text("name")) };
    return { component: TextInput, props, slots };
  },
};

/** The states that only a field of one line has. */
const LINE_FIELD_STATES: readonly ComponentState[] = [
  field(TextInput, "with a unit", ["modelValue", "unit", "hint", "error"]),
  field(TextInput, "with words after its hint", ["modelValue", "hint", "hintAfter"]),
  field(TextInput, "with words after and no hint", ["modelValue", "hintAfter"]),
  // Another element names it, so it draws no label of its own.
  state("named by an element on the screen", TextInput, (text) => ({
    modelValue: text("modelValue"),
    labelledBy: "name-of-the-field",
  })),
  errorWithName,
  field(TextInput, "with words after its label", ["modelValue", "labelAfter"]),
  field(TextInput, "with a hint one press away", ["modelValue", "hint", "hintLabel"]),
  field(TextInput, "with words around a hint one press away", [
    "modelValue",
    "hint",
    "hintLead",
    "hintAfter",
    "hintLabel",
  ]),
  hintWithName,
];

/** One field of each kind in a grid, under names of different lengths. */
const fieldsSideBySide: ComponentState = {
  name: "with names of different lengths",
  drawing: (text) => {
    const [short, long, longer, other] = [
      text("label"),
      text("legend"),
      text("longName"),
      text("group"),
    ];
    const [hint, error, chosen] = [text("hint"), text("error"), text("chosen")];
    const options = [{ id: "one", label: chosen }];
    const slots = {
      default: () => [
        h(TextInput, { modelValue: "", label: short, hint }),
        h(TextArea, { modelValue: "", label: longer }),
        h(SelectField, { modelValue: "one", label: long, options }),
        h(TextInput, { modelValue: "", label: other, error }),
      ],
    };
    return { component: FieldGrid, props: {}, slots };
  },
};

const namedValue: ComponentState = {
  name: "with a line of the app",
  drawing: (text) => {
    const props = {
      name: text("name"),
      value: text("value"),
      label: text("label"),
      copyLabel: text("copyLabel"),
      copiedLabel: text("copiedLabel"),
    };
    // The line is given bare, so that the part is the one that isolates it.
    return { component: NamedValue, props, slots: { default: () => text("line") } };
  },
};

const pageFoot: ComponentState = {
  name: "with the button of a page",
  drawing: (text) => {
    const moreLabel = text("moreLabel");
    const label = text("label");
    const slots = { default: () => h(AppButton, { label }) };
    return { component: PageFoot, props: { moreLabel }, slots };
  },
};

const row = (name: string, machine: boolean): ComponentState =>
  state(name, FieldRow, (text) => ({ label: text("label"), value: text("value"), machine }));

const rowWithWordsAfter: ComponentState = state(
  "with words of the app after its name",
  FieldRow,
  (text) => ({ label: text("label"), labelAfter: text("labelAfter"), value: text("value") }),
);

const rowWithSlot: ComponentState = {
  name: "with what the app puts in the place of its value",
  drawing: (text) => {
    const [label, value] = [text("label"), text("value")];
    const slots = { default: () => h("bdi", value) };
    return { component: FieldRow, props: { label }, slots };
  },
};

interface SelectInRowProps {
  readonly modelValue: string;
  readonly label: string;
  readonly selectLabel: string;
  readonly options: readonly SelectOption[];
  readonly nextLabel: string;
  readonly nextValue: string;
}

/** A row with a select, and the row that its list opens over. */
const SelectInRow: FunctionalComponent<
  SelectInRowProps,
  { "update:modelValue": (id: string) => void }
> = ({ modelValue, label, selectLabel, options, nextLabel, nextValue }, { emit }) => {
  const select = () =>
    h(SelectField, {
      modelValue,
      label: selectLabel,
      options,
      "onUpdate:modelValue": (id: string) => emit("update:modelValue", id),
    });
  return h("dl", [
    h(FieldRow, { label }, { default: select }),
    h(FieldRow, { label: nextLabel, value: nextValue }),
  ]);
};

const rowOverRow: ComponentState = state(
  "with a select, over the next row",
  SelectInRow,
  (text) => ({
    modelValue: "one",
    label: text("label"),
    selectLabel: text("legend"),
    options: [
      { id: "one", label: text("chosen") },
      { id: "two", label: "Map room" },
      { id: "three", label: "Newspaper room" },
    ],
    nextLabel: text("group"),
    nextValue: text("value"),
  }),
);

const headerWithControl: ComponentState = {
  name: "with a note and a control beside its title",
  drawing: (text) => {
    const [title, note, control] = [text("title"), text("note"), text("control")];
    const slots = { aside: () => h(AppButton, { label: control }) };
    return { component: ScreenHeader, props: { title, note }, slots };
  },
};

const appNotice = (
  name: string,
  tone: NoticeTone,
  places: readonly ("title" | "text")[],
): ComponentState =>
  state(name, AppNotice, (text) => ({
    tone,
    ...Object.fromEntries(places.map((place) => [place, text(place)])),
  }));

const noticeWithName: ComponentState = {
  name: "with a name inside its text",
  drawing: (text) => {
    const props = { tone: "warning", title: text("title"), text: "A shelf is full." };
    const slots = { text: sentenceWithName(text("name")) };
    return { component: AppNotice, props, slots };
  },
};

const radioList = (name: string, chosen: string): ComponentState =>
  state(name, RadioList, (text) => ({
    modelValue: chosen,
    legend: text("legend"),
    groups: [
      {
        label: text("group"),
        options: [
          {
            id: "one",
            label: text("first"),
            note: text("note"),
            noteLead: text("noteLead"),
            badge: text("badge"),
          },
        ],
      },
      { options: [{ id: "two", label: text("second") }] },
    ],
  }));

/** A closed select draws its label and the name of the chosen option. */
const closedSelect = (name: string, rest: Record<string, unknown>): ComponentState =>
  state(name, SelectField, (text) => ({
    modelValue: "one",
    label: text("label"),
    options: [
      { id: "one", label: text("chosen") },
      { id: "two", label: "Another" },
    ],
    ...rest,
  }));

/** Sixty to choose from: the chosen one, and shelves. */
const manyOptions = (chosen: string): SelectOption[] => [
  { id: "one", label: chosen },
  ...Array.from({ length: 59 }, (_option, index) => ({
    id: `shelf-${index + 2}`,
    label: `Shelf ${index + 2}`,
  })),
];

/** A select that is open is drawn with its view, which takes what is open and what is pointed at. */
const openSelect = (name: string, rest: Record<string, unknown>): ComponentState =>
  state(name, SelectFieldView, (text) => ({
    modelValue: "one",
    label: text("label"),
    options: [
      { id: "one", label: text("chosen"), note: text("note") },
      {
        id: "two",
        label: text("other"),
        note: text("reason"),
        noteLead: text("noteLead"),
        disabled: true,
      },
    ],
    open: true,
    active: 1,
    byKeys: false,
    ...rest,
  }));

/** The view of the notice of a load: a text that the state does not draw is given as it is. */
const notice = (
  name: string,
  places: readonly ("message" | "loading" | "retry")[],
  load: { loading: boolean; failed: boolean; slow: boolean },
): ComponentState =>
  state(name, LoadNoticeView, (text) => {
    const given = (place: (typeof places)[number]) =>
      places.includes(place) ? text(place) : place;
    return {
      ...load,
      message: given("message"),
      texts: { loading: given("loading"), retry: given("retry") },
    };
  });

/** Two groups of one item each, the first one current; a text that a state does not draw is given as it is. */
const sidebarProps = (text: Text, texts: Partial<FrameTexts>) => ({
  brandName: text("brandName"),
  groups: [
    {
      id: "group",
      label: text("group"),
      items: [{ id: "item", label: text("item"), icon: "info", href: "#item" }],
    },
    {
      id: "second-group",
      label: text("secondGroup"),
      items: [{ id: "second-item", label: text("secondItem"), icon: "info", href: "#item" }],
    },
  ],
  current: "item",
  texts: {
    navigation: text("navigation"),
    toggleSidebar: "Toggle sidebar",
    skipToContent: "Skip to content",
    ...texts,
  },
});

/** The whole frame is drawn in one window only, the default one: the states are drawn all at once. */
const expandedFrame: ComponentState = {
  name: "expanded, with a mark",
  windowWidth: 800,
  drawing: (text) => {
    const props = sidebarProps(text, {
      toggleSidebar: text("toggleSidebar"),
      skipToContent: text("skipToContent"),
    });
    return { component: AppFrame, props, slots: { "brand-mark": () => h("svg") } };
  },
};

const words = (text: Text, place: string): TextPiece => ({ kind: "words", text: text(place) });

const value = (text: Text, place: string, form: ValueForm = "text"): TextPiece => ({
  kind: "value",
  text: text(place),
  form,
});

const line = (kind: "sentence" | "item", ...pieces: readonly TextPiece[]): TextLine => ({
  kind,
  pieces,
});

/** Eight branches, each with its count. */
const eightValues = (text: Text): TextPiece[] =>
  Array.from({ length: 8 }, (_pair, index) => [
    words(text, `branchWords${index + 1}`),
    value(text, `branchCount${index + 1}`, "number"),
  ]).flat();

type Lines = (text: Text) => readonly TextLine[];

/** The lines of each state of a block of text, by the name of the state. */
const BLOCK_LINES: readonly (readonly [name: string, lines: Lines])[] = [
  [
    "with one sentence",
    (text) => [line("sentence", words(text, "onLoan"), value(text, "loans", "number"))],
  ],
  [
    "with two sentences, a list and a note",
    (text) => [
      line("sentence", words(text, "onLoan"), value(text, "loans", "number")),
      line("sentence", words(text, "backBy"), value(text, "returnDay"), words(text, "atAnyBranch")),
      line("item", words(text, "atlases"), value(text, "atlasCount", "number")),
      line("item", words(text, "maps"), value(text, "mapCount", "number")),
      { kind: "note", text: text("leftOut") },
    ],
  ],
  ["with a sentence of eight values", (text) => [line("sentence", ...eightValues(text))]],
  [
    "with a value of 64 characters and no space",
    (text) => [line("sentence", words(text, "shelfMark"), value(text, "longMark"))],
  ],
  [
    "with all its values missing",
    (text) => [
      line("sentence", words(text, "lastReader"), value(text, "noReader", "missing")),
      line("sentence", words(text, "backBy"), value(text, "noDay", "missing")),
    ],
  ],
  [
    "with words from right to left and a value",
    (text) => [
      line(
        "sentence",
        words(text, "arabicOnLoan"),
        value(text, "loans", "number"),
        words(text, "arabicInTheBranch"),
      ),
    ],
  ],
  [
    "with a value from right to left",
    (text) => [
      line(
        "sentence",
        words(text, "lastReader"),
        value(text, "arabicReader"),
        words(text, "readerLoans"),
      ),
    ],
  ],
  // The signs are of the state: a text that is given for a place has none that touches a value.
  [
    "with signs at both sides of its values",
    (text) => [
      line(
        "sentence",
        { kind: "words", text: `${text("keptAtTheDesk")} (“` },
        value(text, "keptBook"),
        { kind: "words", text: `”), ${text("keptWith")} (` },
        value(text, "keptMaps", "number"),
        { kind: "words", text: `), ${text("keptUntil")}` },
      ),
    ],
  ],
  ["with a code", (text) => [line("sentence", words(text, "loanState"), value(text, "stateCode"))]],
  ["with no lines", () => []],
  ...LONG_BLOCK_LINES,
];

/** Lists that show their two columns only in a wide place. */
const WIDE_BLOCKS = new Set(LONG_BLOCK_LINES.map(([name]) => name));

const textStates = BLOCK_LINES.map(([name, lines]) => ({
  ...state(name, TextBlock, (text) => ({ lines: lines(text) })),
  wide: WIDE_BLOCKS.has(name),
}));

/** The sentence of an answer that a limit stopped. */
const overTheLimit: Lines = (text) => [
  line("sentence", value(text, "overCount", "number"), words(text, "overWords")),
];

const ANSWERS_IN_NOTICES: readonly (readonly [name: string, tone: NoticeTone])[] = [
  ["that holds an answer", "warning"],
  ["neutral that holds an answer", "neutral"],
  ["of something wrong that holds an answer", "error"],
];

/** A notice with a block of text inside it, one of each tone. */
const noticeStatesWithAnswer = ANSWERS_IN_NOTICES.map(([name, tone]): ComponentState => ({
  name,
  drawing: (text) => {
    const props = { tone, title: text("limitTitle") };
    const slots = { default: () => h(TextBlock, { lines: overTheLimit(text) }) };
    return { component: AppNotice, props, slots };
  },
}));

/**
 * The lines of each block of text that a state draws: by the name of the state for a block alone, and
 * by its part and name for one inside another part.
 */
export const TEXT_LINES: ReadonlyMap<string, Lines> = new Map([
  ...BLOCK_LINES,
  ...ANSWERS_IN_NOTICES.map(([name]) => [`AppNotice, ${name}`, overTheLimit] as const),
]);

type FieldPlaces = readonly [label: string, value: string, form: ValueForm];

const fieldsBlock = (name: string, places: readonly FieldPlaces[]): ComponentState =>
  state(name, FieldsBlock, (text) => ({
    fields: places.map(([label, given, form]): ShownField => ({
      id: label,
      label: text(label),
      value: { text: text(given), form },
    })),
  }));

/** A cell of a sample: the place of its text and, when it is no text, its form. */
type CellPlace = string | readonly [place: string, form: ValueForm];

/** A column of a sample: its id, its kind and the cells that its rows take in turn. */
type SampleColumn = readonly [id: string, kind: TableColumn["kind"], cells: readonly CellPlace[]];

const cellOf = (text: Text, cell: CellPlace, kind: TableColumn["kind"]) => {
  const [place, form] = typeof cell === "string" ? [cell, kind] : cell;
  return { text: text(place), form };
};

interface TableSample {
  readonly columns: readonly SampleColumn[];
  readonly rows: number;
  readonly order?: TableOrder;
  /** The place of the first row that is here among all, for a table that lacks some. */
  readonly first?: number;
  readonly total?: TableTotal;
  /** The words for a row that has not come, when some rows of the state have no place. */
  readonly waiting?: string;
}

/** A table that is drawn whole; with an order, its columns can be ordered. */
const tableBlock = (
  name: string,
  { columns, rows, order, waiting, ...part }: TableSample,
): ComponentState =>
  state(name, TableBlock, (text) => ({
    name: text("tableName"),
    columns: columns.map(([id, kind]): TableColumn => ({
      id,
      label: text(`${id}Column`),
      kind,
      canOrder: order !== undefined,
    })),
    rows: Array.from({ length: rows }, (_row, index) => ({
      id: `row-${index + 1}`,
      cells: Object.fromEntries(
        columns.map(([id, kind, cells]) => [
          id,
          cellOf(text, cells[index % cells.length] ?? id, kind),
        ]),
      ),
    })),
    // A place is asked for only where its text is drawn.
    texts: {
      empty: rows === 0 ? text("empty") : "No loans yet",
      waiting: waiting === undefined ? "Not here yet" : text(waiting),
    },
    ...part,
    ...(order === undefined ? {} : { order }),
  }));

const TITLES: SampleColumn = ["title", "text", ["bookOne", "bookTwo", "bookThree"]];
const COPIES: SampleColumn = ["copies", "number", ["copiesOne", "copiesTwo", "copiesThree"]];
const SIX_COLUMNS: readonly SampleColumn[] = [
  TITLES,
  COPIES,
  ["author", "text", ["authorOne", "authorTwo", "authorThree"]],
  ["branch", "text", ["branchOne", "branchTwo", "branchThree"]],
  ["reader", "text", ["readerOne", "readerTwo", ["noReader", "missing"]]],
  ["due", "text", ["returnDay", "dayTwo", ["noDay", "missing"]]],
];

/**
 * The places of the rows of a long table. It draws those in sight and no other, so none of these is
 * expected on the screen.
 */
const LONG_ROW_PLACES = ["longBookOne", "longBookTwo", "longCopiesOne", "longCopiesTwo"];
const LONG_WAITING = "longWaiting";

const longTable = (name: string, part: Omit<TableSample, "columns" | "waiting">): ComponentState =>
  tableBlock(name, {
    columns: [
      ["title", "text", ["longBookOne", "longBookTwo"]],
      ["copies", "number", ["longCopiesOne", "longCopiesTwo"]],
    ],
    waiting: LONG_WAITING,
    ...part,
  });

const TABLE_STATES: readonly ComponentState[] = [
  tableBlock("with two columns and three rows", { columns: [TITLES, COPIES], rows: 3 }),
  tableBlock("with six columns and ten rows", { columns: SIX_COLUMNS, rows: 10 }),
  tableBlock("with no rows", { columns: [TITLES, COPIES], rows: 0 }),
  tableBlock("with an order", {
    columns: [TITLES, COPIES],
    rows: 3,
    order: { column: "title", direction: "ascending" },
  }),
  tableBlock("whole, with 200 rows", { columns: [TITLES, COPIES], rows: 200 }),
  longTable("with 1,000 rows, all given", { rows: 1000 }),
  longTable("with 200 rows of 100,000", { rows: 200, total: { kind: "known", count: 100_000 } }),
  longTable("with a total that is not known", { rows: 100, total: { kind: "unknown" } }),
  longTable("with rows that wait", {
    rows: 100,
    first: 100,
    total: { kind: "known", count: 1000 },
  }),
  tableBlock("with a text of four lines", {
    columns: [TITLES, ["summary", "text", ["fourLines", "shortSummary"]]],
    rows: 2,
  }),
  tableBlock("with a column of long identifiers", {
    columns: [TITLES, ["mark", "text", ["longMark", "longMarkTwo", "longMarkThree"]]],
    rows: 3,
  }),
  tableBlock("in Arabic", {
    columns: [
      ["arabicTitle", "text", ["arabicBookOne", "arabicBookTwo"]],
      ["arabicReaderName", "text", ["arabicReader"]],
    ],
    rows: 2,
  }),
];

export const EXAMPLES: readonly ComponentExample[] = [
  {
    component: "AppIcon",
    states: ICON_NAMES.flatMap((icon) =>
      [16, 20, 24].map((size) =>
        state(`${icon} at ${size}`, AppIcon, () => ({ name: icon, size })),
      ),
    ),
  },
  {
    component: "AppButton",
    states: [
      button("with its label", {}),
      button("primary", { variant: "primary" }),
      button("secondary", { variant: "secondary" }),
      button("quiet", { variant: "quiet" }),
      button("with an icon", { icon: "info" }),
      button("that sends a form", { type: "submit" }),
      button("disabled", { disabled: true }),
      button("disabled with an icon", { disabled: true, icon: "info" }),
    ],
  },
  {
    component: "TextInput",
    namesOnly: ["hintLabel"],
    states: [...fieldStates(TextInput), ...LINE_FIELD_STATES, ...LONG_FIELD_STATES],
  },
  {
    component: "TextArea",
    states: [...fieldStates(TextArea), longTextArea],
  },
  { component: "FieldGrid", states: [fieldsSideBySide] },
  {
    component: "FieldRow",
    // The name of the button of a help is read, and need not be on the screen.
    namesOnly: ["hintLabel"],
    states: [
      row("of words", false),
      row("of a machine value", true),
      rowWithWordsAfter,
      rowWithSlot,
      rowOverRow,
      ...LONG_ROW_STATES,
    ],
  },
  {
    component: "NamedValue",
    // What the name opens need not be on the screen until it is open.
    namesOnly: ["label", "value", "copyLabel", "copiedLabel", "line"],
    states: [
      namedValue,
      { ...namedValue, name: "with a name of 40 and a value of 75 characters" },
      { ...namedValue, name: "from right to left" },
    ],
  },
  { component: "PageFoot", namesOnly: ["moreLabel"], states: [pageFoot] },
  {
    component: "StatusBadge",
    states: [state("with its label", StatusBadge, (text) => ({ label: text("label") }))],
  },
  {
    component: "AppNotice",
    states: [
      appNotice("with nothing to say", "neutral", []),
      appNotice("neutral", "neutral", ["title", "text"]),
      appNotice("to be watched", "warning", ["title"]),
      appNotice("of something wrong", "error", ["text"]),
      noticeWithName,
      ...noticeStatesWithAnswer,
    ],
  },
  { component: "TextBlock", states: textStates },
  {
    component: "TableBlock",
    // The name of a table is read, and need not be on the screen.
    namesOnly: ["tableName", ...LONG_ROW_PLACES, LONG_WAITING],
    states: TABLE_STATES,
  },
  {
    component: "FieldsBlock",
    states: [
      fieldsBlock("with three fields", [
        ["nameOfLoans", "loans", "number"],
        ["nameOfBranch", "branchOfTheReader", "text"],
        ["nameOfTheDay", "returnDay", "text"],
      ]),
      fieldsBlock("with a name of 36 characters", [["longFieldName", "loans", "number"]]),
      fieldsBlock("with a missing value", [["nameOfReader", "noReader", "missing"]]),
      fieldsBlock("with a value of 64 characters", [["nameOfMark", "longMark", "text"]]),
    ],
  },
  {
    component: "RadioList",
    states: [radioList("with one chosen", "one"), radioList("with none chosen", "")],
  },
  {
    component: "SelectField",
    states: [
      closedSelect("closed", {}),
      closedSelect("closed, with its label beside", { labelBeside: true }),
      state("closed, with nothing chosen", SelectField, (text) => ({
        modelValue: "",
        label: text("label"),
        options: [{ id: "one", label: "Another" }],
      })),
      state("with no options", SelectField, (text) => ({
        modelValue: "",
        label: text("label"),
        options: [],
      })),
      state("with an option that cannot be chosen", SelectField, (text) => ({
        modelValue: "one",
        label: text("label"),
        options: [
          { id: "one", label: text("chosen") },
          { id: "two", label: "Map room", note: "Ask at the desk", disabled: true },
          { id: "three", label: "Newspaper room" },
        ],
      })),
      state("with 60 options", SelectField, (text) => ({
        modelValue: "one",
        label: text("label"),
        options: manyOptions(text("chosen")),
      })),
      openSelect("open", {}),
      openSelect("open, pointed at by the keys", { byKeys: true }),
    ],
  },
  {
    component: "LoadNotice",
    states: [
      notice("that runs", ["loading"], { loading: true, failed: false, slow: true }),
      notice("that failed", ["message", "retry"], { loading: false, failed: true, slow: false }),
      notice("tried again", ["loading", "retry"], { loading: true, failed: true, slow: true }),
    ],
  },
  {
    component: "ScreenHeader",
    states: [
      state("with its title", ScreenHeader, (text) => ({ title: text("title") })),
      state("with a note", ScreenHeader, (text) => ({
        title: text("title"),
        note: text("note"),
      })),
      headerWithControl,
    ],
  },
  {
    component: "AppFrame",
    namesOnly: ["navigation"],
    states: [
      expandedFrame,
      state("collapsed", AppSidebar, (text) => ({
        ...sidebarProps(text, { toggleSidebar: text("toggleSidebar") }),
        collapsed: true,
        narrow: false,
      })),
      state("narrow", AppSidebar, (text) => ({
        ...sidebarProps(text, {}),
        collapsed: true,
        narrow: true,
      })),
      state("its tooltip", SidebarTooltip, (text) => ({ label: text("label"), top: 0 })),
    ],
  },
];
