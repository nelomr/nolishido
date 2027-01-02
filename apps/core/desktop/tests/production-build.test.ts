// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The production build of the neutral shell, made in memory with its own configuration.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

import { build } from "vite-plus";
import { beforeAll, expect, test, vi } from "vite-plus/test";

import { elementsIn, readMarkup } from "../../../../packages/core/ui/tests/rendered-markup.ts";

const SHELL = fileURLToPath(new URL("../", import.meta.url));
const TOKENS = new URL("../../../../packages/core/ui/src/styles/tokens.css", import.meta.url);

/** The files of a build: the text of each, under its path inside the output directory. */
type Built = ReadonlyMap<string, string>;

const buildShell = async (): Promise<Built> => {
  vi.stubEnv("NODE_ENV", "production");
  const result = await build({ root: SHELL, logLevel: "silent", build: { write: false } });
  vi.unstubAllEnvs();
  const outputs = [result].flat().flatMap((one) => ("output" in one ? one.output : []));
  return new Map(
    outputs.map((file) => {
      const content = file.type === "chunk" ? file.code : file.source;
      return [file.fileName, typeof content === "string" ? content : ""] as const;
    }),
  );
};

let built: Built = new Map();

beforeAll(async () => {
  built = await buildShell();
}, 60_000);

const filesEndingIn = (extension: string): [string, string][] =>
  [...built].filter(([name]) => name.endsWith(extension));

const styleSheets = (): string =>
  filesEndingIn(".css")
    .map(([, css]) => css)
    .join("\n");

const withoutCssComments = (css: string): string => css.replaceAll(/\/\*[\s\S]*?\*\//g, "");

const propertiesDeclaredIn = (css: string): Set<string> =>
  new Set([...withoutCssComments(css).matchAll(/--[\w-]+(?=\s*:)/g)].map(([name]) => name));

/** The mark that ties each component of the scripts to the rules of its scoped styles. */
const styleScopesIn = (text: string): Set<string> =>
  new Set([...text.matchAll(/data-v-[0-9a-f]{8}\b/g)].map(([scope]) => scope));

test("App builds with the package", () => {
  const styles = styleSheets();
  const declared = propertiesDeclaredIn(styles);
  const inScripts = styleScopesIn(
    filesEndingIn(".js")
      .map(([, code]) => code)
      .join("\n"),
  );
  const inStyles = styleScopesIn(styles);

  expect({
    missingTokens: [...propertiesDeclaredIn(readFileSync(TOKENS, "utf8"))].filter(
      (token) => !declared.has(token),
    ),
    componentsWithStyles: inScripts.size > 0,
    componentsWithoutTheirStyles: [...inScripts].filter((scope) => !inStyles.has(scope)),
  }).toEqual({ missingTokens: [], componentsWithStyles: true, componentsWithoutTheirStyles: [] });
});

/**
 * Whether a page has a `style` element or attribute. A page tells no case in its names. A `template`
 * counts as one, because what it holds is not read.
 */
const hasStyle = (page: string): boolean =>
  elementsIn(readMarkup(page.toLowerCase())).some(
    ({ tag, attributes }) => tag === "style" || tag === "template" || attributes.has("style"),
  );

/** A `style` element or attribute written in a piece of markup of a script. */
const WRITTEN_STYLE = /<style[\s>/]|<[a-z][^<>]*\sstyle\s*=/i;
/** A script that makes a style element or a stylesheet of its own. */
const SCRIPTED_STYLE = /createElement\(\s*["'`]style["'`]|new CSSStyleSheet\b/;

test("Built app has its styles in files", () => {
  const pages = filesEndingIn(".html").map(([name, page]) => ({
    name,
    stylesInThePage: hasStyle(page),
  }));
  const scriptsThatBringStyles = filesEndingIn(".js")
    .filter(([, code]) => WRITTEN_STYLE.test(code) || SCRIPTED_STYLE.test(code))
    .map(([name]) => name);

  expect({ pages, scriptsThatBringStyles }).toEqual({
    pages: [{ name: "index.html", stylesInThePage: false }],
    scriptsThatBringStyles: [],
  });
});

/** Every source of a font face, and every stylesheet that the build did not take in. */
const fontSourcesIn = (css: string): string[] => {
  const faces = [...withoutCssComments(css).matchAll(/@font-face\s*\{[^}]*\}/g)];
  const addresses = faces.flatMap(([face]) =>
    [...face.matchAll(/(?:url|local)\(\s*["']?([^"')]*)/g)].map(([, address]) => address ?? ""),
  );
  const imports = [...css.matchAll(/@import[^;]*/g)].map(([rule]) => rule);
  return [...addresses, ...imports];
};

const isFileOfTheBuild = (sheet: string, address: string): boolean => {
  const found = new URL(address, `build:/${sheet}`);
  return found.protocol === "build:" && found.host === "" && built.has(found.pathname.slice(1));
};

test("Built app serves its own fonts", () => {
  const sources = filesEndingIn(".css").flatMap(([sheet, css]) =>
    fontSourcesIn(css).map((address) => ({ sheet, address })),
  );

  expect({
    hasFontSources: sources.length > 0,
    elsewhere: sources
      .filter(({ sheet, address }) => !isFileOfTheBuild(sheet, address))
      .map(({ address }) => address),
  }).toEqual({ hasFontSources: true, elsewhere: [] });
});
