// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Writes, beside the built pages of the developer guide, the licence of every work that they carry. The works are those of
// the modules that are in the bundle, so that a new one cannot be left out. A licence that is not
// found stops the build.
import { readdirSync, readFileSync } from "node:fs";
import { findPackageJSON } from "node:module";
import { basename, dirname, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

import type { Plugin } from "vite-plus";

export const LICENCES_FILE = "third-party-licences.txt";

/** Texts that no installed package holds. */
const TEXTS = resolve(import.meta.dirname, "../../apps/core/guide/licence-texts");

/** The modules that the build adds on its own, by the start of their id, and whose they are. */
const ADDED: readonly (readonly [string, string])[] = [
  ["\0vite/", "vite"],
  ["\0plugin-vue:", "@vitejs/plugin-vue"],
];

const read = (path: string): string => readFileSync(path, "utf8").trim();

const found = <Value>(value: Value | undefined, what: string): Value => {
  if (value === undefined) {
    throw new Error(`licences of the guide: ${what} is not found`);
  }
  return value;
};

const section = (title: string, text: string): string =>
  `${title}\n${"-".repeat(title.length)}\n\n${text}`;

const INSTALLED = "/node_modules/";

/** The folder of the installed package that a module is part of. */
const packageOf = (id: string): string | undefined => {
  const at = id.lastIndexOf(INSTALLED);
  if (at < 0 || id.startsWith("\0")) {
    return undefined;
  }
  const [first = "", second = ""] = id.slice(at + INSTALLED.length).split("/");
  const name = first.startsWith("@") ? `${first}/${second}` : first;
  return `${id.slice(0, at)}${INSTALLED}${name}`;
};

const addedBy = (id: string, from: string): string => {
  const [, name] = found(
    ADDED.find(([start]) => id.startsWith(start)),
    `whose the module ${id.slice(1)}`,
  );
  const manifest = findPackageJSON(name, pathToFileURL(join(from, "package.json")));
  return dirname(found(manifest, name));
};

const packagesOf = (ids: readonly string[]): readonly string[] => {
  const installed = ids.flatMap((id) => packageOf(id) ?? []);
  const theme = found(
    installed.find((folder) => folder.endsWith("/node_modules/vitepress")),
    "the theme among the modules",
  );
  const added = ids.filter((id) => id.startsWith("\0")).map((id) => addedBy(id, theme));
  return [...new Set([...installed, ...added])];
};

const nameOf = (folder: string): string => {
  const manifest: unknown = JSON.parse(read(join(folder, "package.json")));
  const name =
    typeof manifest === "object" && manifest !== null && "name" in manifest
      ? manifest.name
      : undefined;
  return found(typeof name === "string" ? name : undefined, `the name of ${folder}`);
};

/** The file of that tool holds those of all that it and Vite bundle. Only Vite's own is wanted. */
const viteAlone = (text: string): string => {
  const own = /^## vite\n[\s\S]*?^(> MIT License\n[\s\S]*?)(?=\n> # Licenses of bundled)/m.exec(
    text,
  );
  return found(own?.[1], "the part of Vite in its licence file").replaceAll(/^> ?/gm, "").trim();
};

const licenceOf = (folder: string): readonly [string, string] => {
  const name = nameOf(folder);
  const file = found(
    readdirSync(folder).find((entry) => /^licen[sc]e(?:\.md|\.txt)?$/i.test(entry)),
    `the licence file of ${name}`,
  );
  const text = read(join(folder, file));
  return name === "@voidzero-dev/vite-plus-core" ? ["vite", viteAlone(text)] : [name, text];
};

/** One part for each licence text, headed by the packages that have it. */
const packageSections = (ids: readonly string[]): readonly string[] => {
  const namesByText = new Map<string, string[]>();
  for (const [name, text] of packagesOf(ids)
    .map(licenceOf)
    .toSorted(([first], [second]) => first.localeCompare(second))) {
    namesByText.set(text, [...(namesByText.get(text) ?? []), name]);
  }
  return Array.from(namesByText, ([text, names]) => section(names.join(", "), text));
};

/** Every font of the components has its licence beside it. */
const fontSections = (components: string): readonly string[] => {
  const fonts = join(components, "fonts");
  return readdirSync(fonts)
    .filter((file) => file.endsWith(".woff2"))
    .map((file) => basename(file, ".woff2"))
    .map((font) => section(`Font: ${font}`, read(join(fonts, `${font}-OFL.txt`))));
};

const iconSection = (components: string): string => {
  const notices = read(join(components, "THIRD-PARTY-NOTICES.md"));
  const text = /^## Icons\n[\s\S]*?^```text\n([\s\S]*?)\n```/m.exec(notices)?.[1];
  return section("Icons: Lucide, in the components and in VitePress", found(text, "the icons"));
};

const licencesText = (components: string, ids: readonly string[]): string =>
  [
    "Licences of what the developer guide of the Nolishido core is served with.",
    ...fontSections(components),
    iconSection(components),
    ...packageSections(ids),
    // Its reset of styles is copied into the theme of VitePress, so it is no installed package.
    section("Tailwind CSS", read(join(TEXTS, "tailwindcss.txt"))),
    "",
  ].join("\n\n");

/** `components` is the folder of the package whose fonts and icons the guide serves. */
export const thirdPartyLicences = (components: string): Plugin => ({
  name: "guide-third-party-licences",
  generateBundle(_, bundle) {
    // The pages load what the build for the browser makes; the other one only renders them.
    if (this.environment.name !== "client") {
      return;
    }
    // A style sheet renders no script, and its package counts all the same.
    const ids = Object.values(bundle).flatMap((output) =>
      output.type === "chunk"
        ? Object.entries(output.modules)
            .filter(([id, module]) => module.renderedLength > 0 || id.endsWith(".css"))
            .map(([id]) => id)
        : [],
    );
    this.emitFile({
      type: "asset",
      fileName: LICENCES_FILE,
      source: licencesText(components, ids),
    });
  },
});
