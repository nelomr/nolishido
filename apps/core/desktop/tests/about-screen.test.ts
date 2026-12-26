// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The window of the neutral shell, rendered to text and read back, so that a test asks for elements
// and texts rather than for a piece of markup.
import { readFileSync } from "node:fs";

import { PiniaColada } from "@pinia/colada";
import { createPinia } from "pinia";
import { afterEach, expect, test, vi } from "vite-plus/test";
import { createSSRApp } from "vue";
import { parse } from "vue/compiler-sfc";

import { renderedWithoutWarnings } from "../../../../packages/core/ui/tests/rendered-markup.ts";
import AppRoot from "../src/app/app-root.vue";
import { APP_INFO_PORT_KEY } from "../src/features/about/composables/app-info-port-key.ts";
import type { AppInfoPort } from "../src/features/about/ports/app-info-port.ts";

interface MarkupElement {
  readonly tag: string;
  readonly attributes: ReadonlyMap<string, string>;
  readonly children: (MarkupElement | string)[];
}

type Template = NonNullable<ReturnType<typeof parse>["descriptor"]["template"]>;
type Parsed = NonNullable<Template["ast"]>["children"][number];

const REPORTING_SHELL: AppInfoPort = {
  read: () =>
    Promise.resolve({
      productName: "Nolishido Core",
      version: "0.5.0",
      identifier: "com.nolishido.shell",
    }),
};

const FAILING_SHELL: AppInfoPort = {
  read: () => Promise.reject(new Error("the shell does not answer")),
};

const elementOf = (node: Extract<Parsed, { type: 1 }>): MarkupElement => ({
  tag: node.tag,
  attributes: new Map(
    node.props.flatMap((prop) =>
      prop.type === 6 ? [[prop.name, prop.value?.content ?? ""] as const] : [],
    ),
  ),
  children: node.children.flatMap(contentOf),
});

function contentOf(node: Parsed): (MarkupElement | string)[] {
  if (node.type === 1) {
    return [elementOf(node)];
  }
  return node.type === 2 ? [node.content] : [];
}

const readMarkup = (html: string): MarkupElement => {
  const { descriptor, errors } = parse(`<template>${html}</template>`);
  if (errors.length > 0) {
    throw new Error(`Markup that cannot be read: ${html}: ${errors.join("; ")}`);
  }
  const children = (descriptor.template?.ast?.children ?? []).flatMap(contentOf);
  return { tag: "", attributes: new Map(), children };
};

/** The window as it opens, wide enough for an expanded sidebar. */
const drawnWindow = async (port: AppInfoPort): Promise<MarkupElement> => {
  vi.stubGlobal("matchMedia", () => Object.assign(new EventTarget(), { matches: false }));
  const app = createSSRApp(AppRoot);
  app.use(createPinia());
  // While rendering to text, a failed read is a state to draw, as it is in a window, not a failed render.
  app.use(PiniaColada, { queryOptions: { ssrCatchError: true } });
  app.provide(APP_INFO_PORT_KEY, port);
  return readMarkup(await renderedWithoutWarnings(app));
};

const childElements = (element: MarkupElement): MarkupElement[] =>
  element.children.filter((child) => typeof child !== "string");

/** Every element inside, in the order of the document. */
const elementsIn = (element: MarkupElement): MarkupElement[] =>
  childElements(element).flatMap((child) => [child, ...elementsIn(child)]);

const elementsByTag = (element: MarkupElement, ...tags: string[]): MarkupElement[] =>
  elementsIn(element).filter(({ tag }) => tags.includes(tag));

const rawText = (element: MarkupElement): string =>
  element.children.map((child) => (typeof child === "string" ? child : rawText(child))).join("");

const textOf = (element: MarkupElement): string => rawText(element).replaceAll(/\s+/g, " ").trim();

const sidebarsIn = (window: MarkupElement): MarkupElement[] => elementsByTag(window, "nav");

const titlesIn = (window: MarkupElement): string[] => elementsByTag(window, "h1").map(textOf);

const sidebarItemsIn = (window: MarkupElement): string[] =>
  sidebarsIn(window).flatMap((sidebar) => elementsByTag(sidebar, "a").map(textOf));

/** The headings of the content under its title, each with its level. */
const headingsIn = (window: MarkupElement): string[] =>
  elementsByTag(window, "main")
    .flatMap((main) => elementsByTag(main, "h2", "h3", "h4", "h5", "h6"))
    .map((heading) => `${heading.tag} ${textOf(heading)}`);

const currentItemsIn = (window: MarkupElement): string[] =>
  sidebarsIn(window)
    .flatMap(elementsIn)
    .filter(({ attributes }) => (attributes.get("aria-current") ?? "false") !== "false")
    .map(textOf);

/** The terms and descriptions of the description lists of the content, in order. */
const describedValuesIn = (window: MarkupElement): string[] =>
  elementsByTag(window, "main")
    .flatMap((main) => elementsByTag(main, "dl"))
    .flatMap((list) => elementsByTag(list, "dt", "dd"))
    .map((entry) => `${entry.tag} ${textOf(entry)}`);

const alertsIn = (window: MarkupElement): string[] =>
  elementsIn(window)
    .filter(({ attributes }) => attributes.get("role") === "alert")
    .map(textOf);

const IMAGES = new Set(["img", "svg", "picture", "canvas", "object", "video"]);
const CONTROLS = new Set(["a", "button", "summary"]);

/** The elements in order, leaving out each control and what it holds. */
const outsideControls = (element: MarkupElement): MarkupElement[] =>
  childElements(element)
    .filter(({ tag }) => !CONTROLS.has(tag))
    .flatMap((child) => [child, ...outsideControls(child)]);

/** What the sidebar draws before its first item, the icons of its controls aside. */
const topOfSidebar = (window: MarkupElement): MarkupElement[] =>
  sidebarsIn(window).flatMap((sidebar) => {
    const inOrder = elementsIn(sidebar);
    const firstItem = inOrder.findIndex(({ tag }) => tag === "a");
    const before = new Set(inOrder.slice(0, firstItem));
    return outsideControls(sidebar).filter((element) => before.has(element));
  });

const APP_ICON = new URL("../src-tauri/icons-source/icon.svg", import.meta.url);

const spaced = (pathData: string): string => pathData.replaceAll(/\s+/g, " ").trim();

/** The path data of the drawing of the app icon. */
const appIconPaths = (): string[] =>
  [...readFileSync(APP_ICON, "utf8").matchAll(/<path\b[^>]*?\sd="([^"]*)"/g)].map(([, data]) =>
    spaced(data ?? ""),
  );

/** The elements that assistive technology does not get. */
const hiddenIn = (window: MarkupElement): Set<MarkupElement> =>
  new Set(
    elementsIn(window)
      .filter(({ attributes }) => attributes.get("aria-hidden") === "true")
      .flatMap((element) => [element, ...elementsIn(element)]),
  );

const textsDirectlyIn = (element: MarkupElement): string[] =>
  element.children.filter((child) => typeof child === "string").map((text) => text.trim());

/** Each text of the content, in order. */
const textsOfContentIn = (window: MarkupElement): string[] =>
  elementsByTag(window, "main")
    .flatMap(elementsIn)
    .flatMap(textsDirectlyIn)
    .filter((text) => text !== "");

afterEach(() => {
  vi.unstubAllGlobals();
});

test("About screen", async () => {
  const window = await drawnWindow(REPORTING_SHELL);

  expect({
    titles: titlesIn(window),
    headings: headingsIn(window),
    values: describedValuesIn(window),
    texts: textsOfContentIn(window),
    current: currentItemsIn(window),
  }).toEqual({
    titles: ["About"],
    headings: ["h2 Nolishido Core"],
    values: ["dt Version", "dd 0.5.0"],
    texts: ["About", "Nolishido Core", "Version", "0.5.0"],
    current: ["About"],
  });
});

test("Information is not available", async () => {
  const window = await drawnWindow(FAILING_SHELL);

  expect({
    titles: titlesIn(window),
    items: sidebarItemsIn(window),
    alerts: alertsIn(window),
    buttons: elementsByTag(window, "main")
      .flatMap((main) => elementsByTag(main, "button"))
      .map(textOf),
  }).toEqual({
    titles: ["About"],
    items: ["About"],
    alerts: ["The version could not be read."],
    buttons: ["Try again"],
  });
});

test("Icon of the neutral shell", async () => {
  // The shell that fails to answer: the name of the app does not wait for what it reports.
  const window = await drawnWindow(FAILING_SHELL);
  const top = topOfSidebar(window);
  const hidden = hiddenIn(window);

  expect({
    named: top.flatMap(textsDirectlyIn).includes("Nolishido Core"),
    drawings: top
      .filter(({ tag }) => IMAGES.has(tag))
      .map((image) => ({
        paths: elementsByTag(image, "path").map((path) => spaced(path.attributes.get("d") ?? "")),
        hidden: hidden.has(image),
      })),
  }).toEqual({ named: true, drawings: [{ paths: appIconPaths(), hidden: true }] });
});
