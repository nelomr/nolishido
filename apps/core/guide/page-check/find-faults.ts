// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// What VitePress does not refuse by itself in the built guide. Pure: what is read from disk is given.
import { hash } from "node:crypto";

/** A built page, style sheet or text file, with its path inside the built folder. */
export interface BuiltFile {
  readonly path: string;
  readonly text: string;
}

export interface Fault {
  readonly page: string;
  readonly found: string;
}

type HasFile = (path: string) => boolean;

/** The ids of each built file that a link can lead to. */
type Parts = ReadonlyMap<string, ReadonlySet<string>>;

/** A host that no link can name by itself, so that what resolves to it stays in the guide. */
const GUIDE = "https://guide.invalid/";
const GUIDE_HOST = new URL(GUIDE).host;
const REPOSITORY_PATH = "/nelomr/nolishido/";
const WORK_PAGES: ReadonlySet<string> = new Set(["issues", "pull", "pulls", "edit"]);

interface Tag {
  readonly name: string;
  readonly attributes: string;
}

// Names of tags and attributes are read in any case, as a browser reads them.
const tagsOf = (html: string): readonly Tag[] =>
  Array.from(html.matchAll(/<([a-z][a-z0-9-]*)\s([^>]*)>/gi), ([, name = "", attributes = ""]) => ({
    name: name.toLowerCase(),
    attributes: ` ${attributes}`,
  }));

const valuesOf = (text: string, pattern: RegExp): readonly string[] =>
  Array.from(text.matchAll(pattern), ([, value = ""]) => value.replaceAll("&amp;", "&"));

const idsOf = (html: string): ReadonlySet<string> =>
  new Set(tagsOf(html).flatMap((tag) => valuesOf(tag.attributes, /\sid="([^"]*)"/gi)));

const builtPath = (pathname: string): string => {
  const path = decodeURIComponent(pathname.slice(1));
  if (path === "" || path.endsWith("/")) {
    return `${path}index.html`;
  }
  // A page is asked for with no extension; a text file is asked for by its whole name.
  return /\.(?:html|txt)$/.test(path) ? path : `${path}.html`;
};

const guideFault = (target: URL, parts: Parts): string | undefined => {
  const ids = parts.get(builtPath(target.pathname));
  if (ids === undefined) {
    return "a page that does not exist";
  }
  const part = decodeURIComponent(target.hash.slice(1));
  return part === "" || ids.has(part) ? undefined : "a part that does not exist";
};

const repositoryFault = (pathname: string, hasFile: HasFile): string | undefined => {
  const [first = "", branch, ...rest] = pathname.slice(REPOSITORY_PATH.length).split("/");
  if (WORK_PAGES.has(first)) {
    return "a page of the work on the repository";
  }
  const inTree = (first === "blob" || first === "tree") && branch === "main";
  return inTree && !hasFile(decodeURIComponent(rest.join("/")))
    ? "a file that the repository does not have"
    : undefined;
};

const linkFault = (target: URL, parts: Parts, hasFile: HasFile): string | undefined => {
  if (target.host === GUIDE_HOST) {
    return guideFault(target, parts);
  }
  const inRepository = target.host === "github.com" && target.pathname.startsWith(REPOSITORY_PATH);
  return inRepository ? repositoryFault(target.pathname, hasFile) : undefined;
};

const linkFaults = (
  page: string,
  tags: readonly Tag[],
  parts: Parts,
  hasFile: HasFile,
): readonly Fault[] =>
  tags
    .filter((tag) => tag.name === "a")
    .flatMap((tag) => valuesOf(tag.attributes, /\shref="([^"]*)"/gi))
    .flatMap((href) => {
      const fault = linkFault(new URL(href, `${GUIDE}${page}`), parts, hasFile);
      return fault === undefined ? [] : [{ page, found: `link to ${fault}: ${href}` }];
    });

const loadedBy = ({ name, attributes }: Tag): readonly string[] => {
  const loadsHref = name === "link" && !/\srel="canonical"/i.test(attributes);
  return [
    ...valuesOf(attributes, /\ssrc="([^"]*)"/gi),
    ...valuesOf(attributes, /\ssrcset="([^"]*)"/gi).flatMap((set) => set.split(/[\s,]+/)),
    ...(loadsHref ? valuesOf(attributes, /\shref="([^"]*)"/gi) : []),
  ];
};

const hostFaults = (page: string, addresses: readonly string[]): readonly Fault[] =>
  addresses
    .filter((address) => {
      const target = new URL(address, `${GUIDE}${page}`);
      return target.protocol.startsWith("http") && target.host !== GUIDE_HOST;
    })
    .map((address) => ({ page, found: `loaded from another host: ${address}` }));

const allowedScripts = (policy: string): ReadonlySet<string> => {
  const directives = /Content-Security-Policy:(.*)/.exec(policy)?.[1]?.split(";") ?? [];
  const scripts = directives.find((directive) => directive.trim().startsWith("script-src "));
  return new Set(scripts?.trim().split(/\s+/));
};

const scriptFaults = (page: string, html: string, allowed: ReadonlySet<string>): readonly Fault[] =>
  Array.from(html.matchAll(/<script\b([^>]*)>([\s\S]*?)<\/script\b[^>]*>/gi))
    .filter(([, attributes = ""]) => !/\ssrc=/i.test(attributes))
    .map(([, , script = ""]) => `'sha256-${hash("sha256", script, "base64")}'`)
    .filter((source) => !allowed.has(source))
    .map((source) => ({ page, found: `inline script that the policy lacks: ${source}` }));

/** `policy` is the text of the headers file; `hasFile` is asked for a path of the repository. */
export const findFaults = (
  pages: readonly BuiltFile[],
  policy: string,
  hasFile: (path: string) => boolean,
): readonly Fault[] => {
  const html = pages
    .filter((file) => file.path.endsWith(".html"))
    // A space stays for each comment, so that what is on both sides of it does not join.
    .map(({ path, text }) => ({ path, text: text.replaceAll(/<!--[\s\S]*?-->/g, " ") }));
  const texts = pages.filter((file) => file.path.endsWith(".txt"));
  // A text file can be led to, and has no parts.
  const parts: Parts = new Map([
    ...texts.map(({ path }) => [path, new Set<string>()] as const),
    ...html.map(({ path, text }) => [path, idsOf(text)] as const),
  ]);
  const allowed = allowedScripts(policy);
  const pageFaults = html.flatMap(({ path, text }) => {
    const tags = tagsOf(text);
    return [
      ...linkFaults(path, tags, parts, hasFile),
      ...hostFaults(path, tags.flatMap(loadedBy)),
      ...scriptFaults(path, text, allowed),
    ];
  });
  const sheetFaults = pages
    .filter((file) => file.path.endsWith(".css"))
    .flatMap(({ path, text }) =>
      hostFaults(path, valuesOf(text, /(?:url\(\s*["']?|@import\s*["'])([^"')\s]*)/g)),
    );
  return [...pageFaults, ...sheetFaults];
};
