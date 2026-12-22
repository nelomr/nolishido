// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

import { globSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { expect, test } from "vite-plus/test";
import { parse } from "vue/compiler-sfc";

import { EVERY_STATE } from "./component-examples.ts";
import { elementsIn, readMarkup } from "./rendered-markup.ts";

const SOURCES = fileURLToPath(new URL("../src/", import.meta.url));

/** Ways for a script to write a `style` attribute, which the policy of the apps refuses. */
const SCRIPTED_STYLE = /\bcssText\b|setAttribute\(\s*["'`]style["'`]/g;

type Template = NonNullable<ReturnType<typeof parse>["descriptor"]["template"]>;
type TemplateNode = NonNullable<Template["ast"]>["children"][number];
type TemplateElement = Extract<TemplateNode, { type: 1 }>;

/** `style="…"`, `:style` in any of its forms, and `v-html`, which can bring either. */
const styleProps = ({ props }: TemplateElement): string[] =>
  props.flatMap((prop) => {
    if (prop.type === 6) {
      return prop.name === "style" ? ["style attribute"] : [];
    }
    if (prop.name === "html") {
      return ["v-html"];
    }
    const bound = prop.name === "bind" && prop.arg?.type === 4 ? prop.arg.content : "";
    return bound === "style" ? ["style binding"] : [];
  });

const inTemplate = (nodes: readonly TemplateNode[]): string[] =>
  nodes.flatMap((node): string[] => {
    if (node.type !== 1) {
      return [];
    }
    const element = node.tag === "style" ? ["style element"] : [];
    return [...element, ...styleProps(node), ...inTemplate(node.children)];
  });

const inScript = (script: string): string[] =>
  [...script.matchAll(SCRIPTED_STYLE)].map(([found]) => found);

const inSource = (file: string): string[] => {
  const source = readFileSync(join(SOURCES, file), "utf8");
  if (file.endsWith(".ts")) {
    return inScript(source);
  }
  const { descriptor, errors } = parse(source, { filename: file });
  if (errors.length > 0) {
    throw new Error(`${file}: ${errors.join("; ")}`);
  }
  return [
    ...inTemplate(descriptor.template?.ast?.children ?? []),
    ...inScript(descriptor.script?.content ?? ""),
    ...inScript(descriptor.scriptSetup?.content ?? ""),
  ];
};

test("Component is drawn without inline styles", async () => {
  const drawn = await Promise.all(
    EVERY_STATE.map(async ({ id, draw }) =>
      elementsIn(readMarkup(await draw((place) => place)))
        .filter(({ tag, attributes }) => tag === "style" || attributes.has("style"))
        .map(({ tag }) => `${id}: ${tag}`),
    ),
  );
  const written = globSync("**/*.{ts,vue}", { cwd: SOURCES }).flatMap((file) =>
    inSource(file).map((found) => `${file}: ${found}`),
  );

  expect({ drawn: drawn.flat(), written }).toEqual({ drawn: [], written: [] });
});
