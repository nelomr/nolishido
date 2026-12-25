// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// What a component draws, read back from its server rendering with the parser that `vue` ships, so that
// a test asks for elements, names and texts rather than for a piece of markup.
import { type App, type Component, createSSRApp } from "vue";
import { parse } from "vue/compiler-sfc";
import { renderToString } from "vue/server-renderer";

export interface MarkupElement {
  readonly tag: string;
  readonly attributes: ReadonlyMap<string, string>;
  readonly children: (MarkupElement | string)[];
  readonly parent: MarkupElement | null;
}

type Template = NonNullable<ReturnType<typeof parse>["descriptor"]["template"]>;
type Parsed = NonNullable<Template["ast"]>["children"][number];

/** A text as it is drawn: in one element, or as the value of a field. */
export interface DrawnText {
  readonly text: string;
  /** The nearest element around it that isolates its direction. */
  readonly isolation: MarkupElement | null;
}

/** The markup of an app. A warning of Vue while it draws, such as a wrong prop, is an error. */
export const renderedWithoutWarnings = async (app: App): Promise<string> => {
  const warnings: string[] = [];
  app.config.warnHandler = (message) => {
    warnings.push(message);
  };
  const html = await renderToString(app);
  if (warnings.length > 0) {
    throw new Error(`Vue warned while drawing: ${warnings.join("; ")}`);
  }
  return html;
};

export const rendered = (
  component: Component,
  props: Record<string, unknown> = {},
): Promise<string> => renderedWithoutWarnings(createSSRApp(component, props));

const collapsed = (text: string): string => text.replaceAll(/\s+/g, " ").trim();

const attributesOf = (node: Extract<Parsed, { type: 1 }>): Map<string, string> =>
  new Map(
    node.props.flatMap((prop) =>
      prop.type === 6 ? [[prop.name, prop.value?.content ?? ""] as const] : [],
    ),
  );

const adopt = (parent: MarkupElement, nodes: readonly Parsed[]): void => {
  for (const node of nodes) {
    if (node.type === 2) {
      parent.children.push(node.content);
    }
    if (node.type === 1) {
      const element = { tag: node.tag, attributes: attributesOf(node), children: [], parent };
      parent.children.push(element);
      // A page keeps what is in a template out of the document: it is not drawn, and names nothing.
      if (node.tag !== "template") {
        adopt(element, node.children);
      }
    }
  }
};

export const readMarkup = (html: string): MarkupElement => {
  // Without the comments that Vue writes around a fragment: next to one, the parser drops a space
  // that a page shows.
  const { descriptor, errors } = parse(`<template>${html}</template>`, {
    templateParseOptions: { comments: false },
  });
  if (errors.length > 0) {
    throw new Error(`Markup that cannot be read: ${html}: ${errors.join("; ")}`);
  }
  const root = { tag: "", attributes: new Map<string, string>(), children: [], parent: null };
  adopt(root, descriptor.template?.ast?.children ?? []);
  return root;
};

export const childElements = (element: MarkupElement): MarkupElement[] =>
  element.children.filter((child) => typeof child !== "string");

/** Every element inside, in the order of the document. */
export const elementsIn = (element: MarkupElement): MarkupElement[] =>
  childElements(element).flatMap((child) => [child, ...elementsIn(child)]);

export const elementsByTag = (element: MarkupElement, tag: string): MarkupElement[] =>
  elementsIn(element).filter((found) => found.tag === tag);

/** The element and everything around it, nearest first. */
const lineage = (element: MarkupElement): MarkupElement[] =>
  element.parent === null ? [element] : [element, ...lineage(element.parent)];

export const isHidden = (element: MarkupElement): boolean =>
  lineage(element).some(({ attributes }) => attributes.get("aria-hidden") === "true");

const rawText = (element: MarkupElement, skip: (child: MarkupElement) => boolean): string =>
  element.children
    .map((child) => {
      if (typeof child === "string") {
        return child;
      }
      return skip(child) ? "" : rawText(child, skip);
    })
    .join("");

export const textOf = (element: MarkupElement): string => collapsed(rawText(element, () => false));

/** What each element with a role says, such as each place for alerts; an empty one says nothing. */
export const textsOfRole = (root: MarkupElement, role: string): string[] =>
  elementsIn(root)
    .filter(({ attributes }) => attributes.get("role") === role)
    .map(textOf);

/** The text of an element as assistive technology gets it. */
export const exposedTextOf = (element: MarkupElement): string =>
  collapsed(rawText(element, (child) => child.attributes.get("aria-hidden") === "true"));

/** The elements with a role that is written on them. */
export const elementsByRole = (element: MarkupElement, role: string): MarkupElement[] =>
  elementsIn(element).filter(({ attributes }) => attributes.get("role") === role);

/** Each text that is marked with a language, as the element that carries the mark holds it. */
export const markedTexts = (root: MarkupElement): { lang: string; text: string }[] =>
  elementsIn(root).flatMap((element) => {
    const lang = element.attributes.get("lang");
    return lang === undefined ? [] : [{ lang, text: textOf(element) }];
  });

/** The elements that a list of ids points to; an id used twice points to its first element. */
export const referenced = (root: MarkupElement, ids: string | undefined): MarkupElement[] => {
  const all = elementsIn(root);
  return (ids ?? "")
    .split(/\s+/)
    .filter((id) => id !== "")
    .flatMap((id) => all.find(({ attributes }) => attributes.get("id") === id) ?? []);
};

const referencedText = (root: MarkupElement, ids: string | undefined): string =>
  collapsed(referenced(root, ids).map(exposedTextOf).join(" "));

const isLabelOf = (root: MarkupElement, label: MarkupElement, field: MarkupElement): boolean => {
  const target = label.attributes.get("for");
  return target === undefined
    ? lineage(field).includes(label)
    : referenced(root, target)[0] === field;
};

/** The name that a field takes from a label on the screen. */
export const visibleNameOfField = (root: MarkupElement, field: MarkupElement): string => {
  const labelledBy = field.attributes.get("aria-labelledby");
  if (labelledBy !== undefined) {
    return referencedText(root, labelledBy);
  }
  const labels = elementsByTag(root, "label").filter((label) => isLabelOf(root, label, field));
  return collapsed(labels.map(exposedTextOf).join(" "));
};

export const nameOfButton = (root: MarkupElement, button: MarkupElement): string => {
  const labelledBy = button.attributes.get("aria-labelledby");
  if (labelledBy !== undefined) {
    return referencedText(root, labelledBy);
  }
  return button.attributes.get("aria-label") ?? exposedTextOf(button);
};

export const descriptionOf = (root: MarkupElement, element: MarkupElement): string =>
  referencedText(root, element.attributes.get("aria-describedby"));

const isGroup = ({ tag, attributes }: MarkupElement): boolean =>
  tag === "fieldset" || ["group", "radiogroup"].includes(attributes.get("role") ?? "");

/** The groups inside an element that are in no other group inside it. */
export const groupsIn = (element: MarkupElement): MarkupElement[] =>
  childElements(element).flatMap((child) => (isGroup(child) ? [child] : groupsIn(child)));

/** The name of a group: from the elements that it names, or else from its legend. */
export const nameOfGroup = (root: MarkupElement, group: MarkupElement): string => {
  const labelledBy = group.attributes.get("aria-labelledby");
  if (labelledBy !== undefined) {
    return referencedText(root, labelledBy);
  }
  const legends = childElements(group).filter(({ tag }) => tag === "legend");
  return collapsed(legends.map(exposedTextOf).join(" "));
};

/** `bdi`, or `dir="auto"`: the two ways of markup to isolate a text and take its own direction. */
const isolates = ({ tag, attributes }: MarkupElement): boolean =>
  tag === "bdi" || attributes.get("dir") === "auto";

const drawnIn = (element: MarkupElement): DrawnText[] => {
  const value = element.tag === "input" ? element.attributes.get("value") : undefined;
  const isolation = lineage(element).find(isolates) ?? null;
  const texts = [...element.children.filter((child) => typeof child === "string"), value ?? ""];
  return texts
    .map(collapsed)
    .filter((text) => text !== "")
    .map((text) => ({ text, isolation }));
};

export const drawnTexts = (root: MarkupElement): DrawnText[] =>
  [root, ...elementsIn(root)].flatMap(drawnIn);

/** Everything that the elements which isolate a direction hold, one entry for each that is not empty. */
export const isolatedContents = (root: MarkupElement): string[] =>
  elementsIn(root)
    .filter(isolates)
    .map((element) =>
      element.tag === "input" ? collapsed(element.attributes.get("value") ?? "") : textOf(element),
    )
    .filter((content) => content !== "");
