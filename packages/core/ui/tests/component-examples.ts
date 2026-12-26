// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Every component of the package, in each of its states: what is drawn, with the texts it is given. A state
// asks for each one by the name of its place.
import { type Component, type FunctionalComponent, h, type VNodeChild } from "vue";

import { ICON_SHAPES, type IconName } from "../src/atoms/icon-shapes.ts";
import AppSidebar from "../src/frame/app-sidebar.vue";
import SidebarTooltip from "../src/frame/sidebar-tooltip.vue";
import {
  AppButton,
  AppFrame,
  AppIcon,
  AppNotice,
  FieldGrid,
  FieldRow,
  type FrameTexts,
  type NoticeTone,
  RadioList,
  ScreenHeader,
  SelectField,
  type SelectOption,
  StatusBadge,
  TextArea,
  TextInput,
} from "../src/index.ts";
import LoadNoticeView from "../src/molecules/load-notice-view.vue";
import SelectFieldView from "../src/molecules/select-field-view.vue";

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
}

export interface ComponentExample {
  readonly component: string;
  readonly states: readonly ComponentState[];
  /** The places of the texts that only name something, and so are not expected on the screen. */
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

const row = (name: string, machine: boolean): ComponentState =>
  state(name, FieldRow, (text) => ({ label: text("label"), value: text("value"), machine }));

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
    states: [...fieldStates(TextInput), ...LINE_FIELD_STATES],
  },
  {
    component: "TextArea",
    states: [...fieldStates(TextArea), longTextArea],
  },
  { component: "FieldGrid", states: [fieldsSideBySide] },
  {
    component: "FieldRow",
    states: [row("of words", false), row("of a machine value", true), rowWithSlot, rowOverRow],
  },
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
