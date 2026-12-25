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
  /** The at-rules around the declaration, outermost first, as `@name params`; a layer is none. */
  readonly conditions: readonly string[];
  /** The cascade layer that holds the declaration, by its whole name. */
  readonly layer: string | undefined;
  readonly property: string;
  readonly value: string;
}

/** A `.css` file, or one `style` block of a `.vue` file. */
export interface StyleSheet {
  readonly file: string;
  /** Whether it has a block of a cascade layer. */
  readonly layered: boolean;
  /** The layers whose order it says before anything else; empty when it begins otherwise. */
  readonly order: readonly string[];
}

export interface PackageStyles {
  readonly sheets: readonly StyleSheet[];
  readonly declarations: readonly StyleDeclaration[];
  /** Every at-rule, also the ones with no body, as `@name params`. */
  readonly atRules: readonly string[];
}

type Parsed = NonNullable<ReturnType<typeof compileStyle>["rawResult"]>["root"];
type ParsedNode = Parsed["nodes"][number];
type Place = Pick<StyleDeclaration, "file" | "selector" | "conditions" | "layer">;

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

/** A layer inside another one is named after both. */
const layerInside = (outer: string | undefined, name: string): string =>
  outer === undefined ? name : `${outer}.${name}`;

const declarationsIn = (nodes: readonly ParsedNode[], place: Place): StyleDeclaration[] =>
  nodes.flatMap((node): StyleDeclaration[] => {
    if (node.type === "decl") {
      return [{ ...place, property: node.prop, value: node.value }];
    }
    if (node.type === "rule") {
      return declarationsIn(node.nodes, { ...place, selector: node.selector });
    }
    if (node.type === "atrule" && node.name === "layer") {
      const layer = layerInside(place.layer, node.params);
      return declarationsIn(node.nodes ?? [], { ...place, layer });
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

const orderSaidFirst = (root: Parsed): string[] => {
  const first = root.nodes.find((node) => node.type !== "comment");
  const isOrder = first?.type === "atrule" && first.name === "layer" && first.nodes === undefined;
  return isOrder ? first.params.split(",").map((name) => name.trim()) : [];
};

const hasLayerBlock = (root: Parsed): boolean =>
  root.nodes.some(
    (node) => node.type === "atrule" && node.name === "layer" && node.nodes !== undefined,
  );

export const readPackageStyles = (): PackageStyles => {
  const sheets = globSync("**/*.{css,vue}", { cwd: SOURCES }).flatMap((path) => {
    const file = path.replaceAll("\\", "/");
    return styleSheets(file).map((source) => ({ file, root: parseSheet(file, source) }));
  });
  return {
    sheets: sheets.map(({ file, root }) => ({
      file,
      layered: hasLayerBlock(root),
      order: orderSaidFirst(root),
    })),
    declarations: sheets.flatMap(({ file, root }) =>
      declarationsIn(root.nodes, { file, selector: "", conditions: [], layer: undefined }),
    ),
    atRules: sheets.flatMap(({ root }) => atRulesIn(root)),
  };
};
