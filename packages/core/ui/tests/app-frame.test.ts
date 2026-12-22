// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { afterEach, expect, test, vi } from "vite-plus/test";
import { h, type VNode } from "vue";

import AppSidebar from "../src/frame/app-sidebar.vue";
import {
  AppFrame,
  AppIcon,
  type FrameTexts,
  type IconName,
  type SidebarGroup,
} from "../src/index.ts";
import {
  childElements,
  elementsByTag,
  elementsIn,
  isHidden,
  type MarkupElement,
  nameOfButton as nameOf,
  readMarkup,
  rendered,
  textOf,
} from "./rendered-markup.ts";
import { openWindow } from "./window-width.ts";

const BRAND = "Example Station";
const CONTENT = "The screen on show";
const TEXTS: FrameTexts = {
  navigation: "Sections",
  toggleSidebar: "Toggle sidebar",
  skipToContent: "Skip to content",
};
const GROUPS: readonly SidebarGroup[] = [
  {
    id: "workstation",
    label: "Workstation",
    items: [
      { id: "ask", label: "Ask", icon: "info", href: "#ask" },
      { id: "history", label: "History", icon: "chevron-down", href: "#history" },
    ],
  },
  {
    id: "system",
    label: "System",
    items: [{ id: "about", label: "About", icon: "panel-left-open", href: "#about" }],
  },
];
const PROPS = { brandName: BRAND, groups: GROUPS, current: "history", texts: TEXTS };
const MARK = { "brand-mark": () => h("svg", { "data-mark": "" }) };
const DRAWINGS = {
  "sidebar-edge": () => h("svg", { "data-drawing": "side" }),
  "current-mark": () => h("svg", { "data-drawing": "current" }),
};

type Slots = Record<string, () => VNode>;

/** The frame as it opens in a window of this width. */
const drawnFrame = async (width = 800, slots: Slots = {}): Promise<MarkupElement> => {
  openWindow(width);
  return readMarkup(await rendered({ render: () => h(AppFrame, PROPS, slots) }));
};

/** The sidebar by itself, in a window wide enough for its button. */
const drawnSidebar = async (collapsed: boolean, slots: Slots = {}): Promise<MarkupElement> => {
  const props = { ...PROPS, collapsed, narrow: false };
  return readMarkup(await rendered({ render: () => h(AppSidebar, props, slots) }));
};

const areas = (root: MarkupElement, tag: string, role: string): MarkupElement[] =>
  elementsIn(root).filter((found) => found.tag === tag || found.attributes.get("role") === role);

/** The element and everything around it, nearest first. */
const around = (element: MarkupElement): MarkupElement[] =>
  element.parent === null ? [element] : [element, ...around(element.parent)];

const buttonsIn = (root: MarkupElement) =>
  elementsByTag(root, "button").map((button) => ({
    name: nameOf(root, button),
    expanded: button.attributes.get("aria-expanded"),
  }));

const linkNamesInNavigation = (root: MarkupElement): string[] =>
  areas(root, "nav", "navigation").flatMap((navigation) =>
    elementsByTag(navigation, "a").map((link) => nameOf(root, link)),
  );

/** The shapes of each drawing inside, without the marks of scoped styles. */
const drawingsIn = (element: MarkupElement): string[] =>
  elementsByTag(element, "svg").map((drawing) =>
    childElements(drawing)
      .map(({ tag, attributes }) => {
        const own = [...attributes].filter(([name]) => !name.startsWith("data-v-"));
        return `${tag} ${own.map(([name, value]) => `${name}=${value}`).join(" ")}`;
      })
      .join("; "),
  );

const iconDrawing = async (name: IconName): Promise<string[]> =>
  drawingsIn(readMarkup(await rendered(AppIcon, { name })));

const unfolded = (element: MarkupElement): boolean =>
  around(element).every(({ tag, attributes }) => tag !== "details" || attributes.has("open"));

/** The elements of the sidebar that hold the name of the app and are not hidden. */
const brandNames = (root: MarkupElement): MarkupElement[] =>
  areas(root, "nav", "navigation")
    .flatMap(elementsIn)
    .filter((found) =>
      found.children.some((child) => typeof child === "string" && child.includes(BRAND)),
    )
    .filter((found) => !isHidden(found));

const IMAGES = new Set(["img", "svg", "picture", "canvas"]);
const WITH_OWN_DRAWINGS = new Set(["a", "button", "summary", "ul"]);

const isImageOrEmptyBox = (element: MarkupElement): boolean =>
  IMAGES.has(element.tag) || (textOf(element) === "" && childElements(element).length === 0);

/** Images and empty boxes in the part that holds the name and the button, controls aside. */
const besideTheName = (root: MarkupElement): string[] => {
  const [name] = brandNames(root);
  const [button] = elementsByTag(root, "button");
  if (name === undefined || button === undefined) {
    return [];
  }
  const top = around(name).find((holder) => around(button).includes(holder));
  return elementsIn(top ?? root)
    .filter((found) => !around(found).some(({ tag }) => WITH_OWN_DRAWINGS.has(tag)))
    .filter(isImageOrEmptyBox)
    .map(({ tag }) => tag);
};

const brandWithMark = (root: MarkupElement) => ({
  named: brandNames(root).length > 0,
  marks: areas(root, "nav", "navigation")
    .flatMap(elementsIn)
    .filter(({ attributes }) => attributes.has("data-mark"))
    .map((mark) => ({ announced: !isHidden(mark) })),
});

/** Where each drawing of the app is in the sidebar, and whether assistive technology gets it. */
const drawingsOfTheApp = (root: MarkupElement) => {
  const inSidebar = areas(root, "nav", "navigation").flatMap(elementsIn);
  const drawn = (name: string) =>
    inSidebar.filter(({ attributes }) => attributes.get("data-drawing") === name);
  const itemHolding = (drawing: MarkupElement) => {
    const link = around(drawing).find(({ tag }) => tag === "a");
    return link === undefined ? "no item" : nameOf(root, link);
  };
  return {
    side: drawn("side").map((drawing) => ({ announced: !isHidden(drawing) })),
    current: drawn("current").map((drawing) => ({
      item: itemHolding(drawing),
      announced: !isHidden(drawing),
    })),
  };
};

afterEach(() => {
  vi.unstubAllGlobals();
});

test("Areas of the window", async () => {
  const root = await drawnFrame(800, { default: () => h("p", CONTENT) });

  const navigations = areas(root, "nav", "navigation").map((found) => nameOf(root, found));
  const mains = areas(root, "main", "main").map((found) => textOf(found).includes(CONTENT));

  expect({ navigations, mains }).toEqual({ navigations: ["Sections"], mains: [true] });
});

test("Two groups", async () => {
  const root = await drawnFrame();

  const lists = areas(root, "nav", "navigation")
    .flatMap(elementsIn)
    .filter(({ tag }) => tag === "ul" || tag === "ol")
    .map((list) => ({
      title: nameOf(root, list),
      unfolded: unfolded(list),
      links: elementsByTag(list, "a").map((link) => ({
        name: nameOf(root, link),
        href: link.attributes.get("href"),
        drawings: drawingsIn(link),
      })),
    }));

  const link = async (name: string, href: string, icon: IconName) => ({
    name,
    href,
    drawings: await iconDrawing(icon),
  });
  expect(lists).toEqual([
    {
      title: "Workstation",
      unfolded: true,
      links: [await link("Ask", "#ask", "info"), await link("History", "#history", "chevron-down")],
    },
    {
      title: "System",
      unfolded: true,
      links: [await link("About", "#about", "panel-left-open")],
    },
  ]);
});

test("Screen on show", async () => {
  const root = await drawnFrame();

  const marked = elementsIn(root)
    .filter(({ attributes }) => (attributes.get("aria-current") ?? "false") !== "false")
    .map((found) => ({ name: nameOf(root, found), as: found.attributes.get("aria-current") }));

  expect(marked).toEqual([{ name: "History", as: "page" }]);
});

test("Collapse and expand", async () => {
  const expanded = buttonsIn(await drawnSidebar(false));
  const collapsed = buttonsIn(await drawnSidebar(true));

  expect({ expanded, collapsed }).toEqual({
    expanded: [{ name: "Toggle sidebar", expanded: "true" }],
    collapsed: [{ name: "Toggle sidebar", expanded: "false" }],
  });
});

test("Either side of the limit", async () => {
  const seenAt = async (width: number) => {
    const root = await drawnFrame(width);
    return { buttons: buttonsIn(root), items: linkNamesInNavigation(root) };
  };
  const items = ["Ask", "History", "About"];

  const at728 = await seenAt(728);
  const at727 = await seenAt(727);

  expect({ at728, at727 }).toEqual({
    at728: { buttons: [{ name: "Toggle sidebar", expanded: "true" }], items },
    at727: { buttons: [], items },
  });
});

test("Name of an icon", async () => {
  const root = await drawnSidebar(true);

  expect(linkNamesInNavigation(root)).toEqual(["Ask", "History", "About"]);
});

test("App with no mark", async () => {
  const root = await drawnFrame();

  expect({ named: brandNames(root).length > 0, beside: besideTheName(root) }).toEqual({
    named: true,
    beside: [],
  });
});

test("App with a mark", async () => {
  const expanded = brandWithMark(await drawnFrame(800, MARK));
  const collapsed = brandWithMark(await drawnSidebar(true, MARK));

  const both = { named: true, marks: [{ announced: false }] };
  expect({ expanded, collapsed }).toEqual({ expanded: both, collapsed: both });
});

test("App with its own drawings", async () => {
  const expanded = drawingsOfTheApp(await drawnSidebar(false, DRAWINGS));
  const collapsed = drawingsOfTheApp(await drawnSidebar(true, DRAWINGS));
  const framed = drawingsOfTheApp(await drawnFrame(800, DRAWINGS));

  const placed = {
    side: [{ announced: false }],
    current: [{ item: "History", announced: false }],
  };
  expect({ expanded, collapsed, framed }).toEqual({
    expanded: placed,
    collapsed: placed,
    framed: placed,
  });
});
