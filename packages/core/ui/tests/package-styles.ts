// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The styles of the package as they are written: every `.css` file and every `style` block of a `.vue`
// file under the sources, so that a component added later is read with no change here.
import { globSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { compileStyle, parse } from "vue/compiler-sfc";

const SOURCES = fileURLToPath(new URL("../src/", import.meta.url));

export const TOKEN_FILE = "styles/tokens.css";

export interface StyleDeclaration {
  readonly file: string;
  readonly selector: string;
  /** The at-rules around the declaration, outermost first, as `@name params`. */
  readonly conditions: readonly string[];
  readonly property: string;
  readonly value: string;
}

export interface PackageStyles {
  readonly declarations: readonly StyleDeclaration[];
  /** Every at-rule, also the ones with no body, as `@name params`. */
  readonly atRules: readonly string[];
}

type Parsed = NonNullable<ReturnType<typeof compileStyle>["rawResult"]>["root"];
type ParsedNode = Parsed["nodes"][number];
type Place = Pick<StyleDeclaration, "file" | "selector" | "conditions">;

const styleSheets = (file: string): string[] => {
  const source = readFileSync(join(SOURCES, file), "utf8");
  if (!file.endsWith(".vue")) {
    return [source];
  }
  const { descriptor, errors } = parse(source, { filename: file });
  if (errors.length > 0) {
    throw new Error(`${file}: ${errors.join("; ")}`);
  }
  return descriptor.styles.map((block) => block.content);
};

const parseSheet = (file: string, source: string): Parsed => {
  const { rawResult, errors } = compileStyle({ source, filename: file, id: "package-styles" });
  if (errors.length > 0 || rawResult === undefined) {
    throw new Error(`${file}: ${errors.join("; ")}`);
  }
  return rawResult.root;
};

const declarationsIn = (nodes: readonly ParsedNode[], place: Place): StyleDeclaration[] =>
  nodes.flatMap((node): StyleDeclaration[] => {
    if (node.type === "decl") {
      return [{ ...place, property: node.prop, value: node.value }];
    }
    if (node.type === "rule") {
      return declarationsIn(node.nodes, { ...place, selector: node.selector });
    }
    if (node.type === "atrule") {
      const conditions = [...place.conditions, `@${node.name} ${node.params}`];
      return declarationsIn(node.nodes ?? [], { ...place, conditions });
    }
    return [];
  });

const atRulesIn = (root: Parsed): string[] => {
  const found: string[] = [];
  root.walkAtRules((rule) => {
    found.push(`@${rule.name} ${rule.params}`);
  });
  return found;
};

export const readPackageStyles = (): PackageStyles => {
  const sheets = globSync("**/*.{css,vue}", { cwd: SOURCES }).flatMap((path) => {
    const file = path.replaceAll("\\", "/");
    return styleSheets(file).map((source) => ({ file, root: parseSheet(file, source) }));
  });
  return {
    declarations: sheets.flatMap(({ file, root }) =>
      declarationsIn(root.nodes, { file, selector: "", conditions: [] }),
    ),
    atRules: sheets.flatMap(({ root }) => atRulesIn(root)),
  };
};
