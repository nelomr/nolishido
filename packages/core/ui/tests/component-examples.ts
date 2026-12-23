// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Every component of the package, in each of its states, for the rules that all of them keep. A state is
// drawn with the texts it is given: it asks for each one by the name of its place.
import { type Component, h } from "vue";

import { ICON_SHAPES, type IconName } from "../src/atoms/icon-shapes.ts";
import AppSidebar from "../src/frame/app-sidebar.vue";
import SidebarTooltip from "../src/frame/sidebar-tooltip.vue";
import {
  AppButton,
  AppFrame,
  AppIcon,
  FieldRow,
  type FrameTexts,
  ScreenHeader,
  TextInput,
} from "../src/index.ts";
import LoadNoticeView from "../src/molecules/load-notice-view.vue";
import { rendered } from "./rendered-markup.ts";
import { openWindow } from "./window-width.ts";

export type Text = (place: string) => string;

export interface ComponentState {
  readonly name: string;
  readonly draw: (text: Text) => Promise<string>;
}

interface ComponentExample {
  readonly component: string;
  readonly states: readonly ComponentState[];
  /** The places of the texts that only name something, and so are not expected on the screen. */
  readonly namesOnly?: readonly string[];
}

const state = (
  name: string,
  component: Component,
  props: (text: Text) => Record<string, unknown>,
): ComponentState => ({ name, draw: (text) => rendered(component, props(text)) });

const isIconName = (name: string): name is IconName => Object.hasOwn(ICON_SHAPES, name);

export const ICON_NAMES: readonly IconName[] = Object.keys(ICON_SHAPES).filter(isIconName);

const button = (name: string, rest: Record<string, unknown>): ComponentState =>
  state(name, AppButton, (text) => ({ label: text("label"), ...rest }));

const field = (
  name: string,
  places: readonly ("modelValue" | "hint" | "error")[],
  rest: Record<string, unknown> = {},
): ComponentState =>
  state(name, TextInput, (text) => ({
    modelValue: "",
    label: text("label"),
    ...Object.fromEntries(places.map((place) => [place, text(place)])),
    ...rest,
  }));

const row = (name: string, machine: boolean): ComponentState =>
  state(name, FieldRow, (text) => ({ label: text("label"), value: text("value"), machine }));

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

/** One group with one item, the current one; a text that a state does not draw is given as it is. */
const sidebarProps = (text: Text, texts: Partial<FrameTexts>) => ({
  brandName: text("brandName"),
  groups: [
    {
      id: "group",
      label: text("group"),
      items: [{ id: "item", label: text("item"), icon: "info", href: "#item" }],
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
  draw: (text) => {
    openWindow(800);
    const props = sidebarProps(text, {
      toggleSidebar: text("toggleSidebar"),
      skipToContent: text("skipToContent"),
    });
    return rendered({ render: () => h(AppFrame, props, { "brand-mark": () => h("svg") }) });
  },
};

const EXAMPLES: readonly ComponentExample[] = [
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
    states: [
      field("empty", []),
      field("filled", ["modelValue"]),
      field("with a hint", ["modelValue", "hint"]),
      field("with an error", ["modelValue", "error"]),
      field("with a hint and an error", ["modelValue", "hint", "error"]),
      field("disabled", ["modelValue", "hint"], { disabled: true }),
    ],
  },
  {
    component: "FieldRow",
    states: [row("of words", false), row("of a machine value", true)],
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
    states: [state("with its title", ScreenHeader, (text) => ({ title: text("title") }))],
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

export const EVERY_STATE = EXAMPLES.flatMap(({ component, states, namesOnly = [] }) =>
  states.map(({ name, draw }) => ({ id: `${component}, ${name}`, draw, namesOnly })),
);

/** The places a state takes a text for, found by drawing it once. */
export const placesOf = async ({ draw }: Pick<ComponentState, "draw">): Promise<string[]> => {
  const places = new Set<string>();
  await draw((place) => {
    places.add(place);
    return place;
  });
  return [...places];
};
