// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Core boundary scan: pure decision over an in-memory snapshot of the tree.
// No fs, git, network or clock; `node:crypto` only for the denylist digest.
import { createHash } from "node:crypto";

export type Rule =
  | "private-path"
  | "private-app-name"
  | "denylisted-name"
  | "licence-header"
  | "package-licence-file"
  | "published-set";

export type BoundaryTerms = {
  readonly privatePaths: readonly string[];
  readonly privateAppNames: readonly string[];
  readonly denylistSha256: readonly string[];
  readonly publishedCrates: readonly string[];
  readonly publishedPackages: readonly string[];
  /** The licence expression of each published package that carries third-party works. */
  readonly packageLicences: Readonly<Record<string, string>>;
  readonly repository: string;
  readonly headerExtensions: readonly string[];
  readonly termExcludedPaths: readonly string[];
};

export type ScanFile = { readonly path: string; readonly text: string };

export type ScanCrate = {
  readonly name: string;
  readonly publishable: boolean;
  readonly license: string | null;
  readonly repository: string | null;
  readonly dir: string;
};

export type ScanPackage = {
  readonly name: string;
  readonly private: boolean;
  readonly license: string | null;
  readonly repositoryUrl: string | null;
  readonly dir: string;
};

export type ScanLicense = { readonly dir: string; readonly sameAsRoot: boolean };

export type ScanInput = {
  readonly terms: BoundaryTerms;
  readonly files: readonly ScanFile[];
  readonly crates: readonly ScanCrate[];
  readonly packages: readonly ScanPackage[];
  readonly licenses: readonly ScanLicense[];
};

export type Finding = {
  readonly path: string;
  readonly line?: number;
  readonly rule: Rule;
  readonly term?: string;
  readonly expected?: string;
};

const LINE_BREAK = /\r?\n/;
const WORD = /[a-z0-9-]+/g;
const HEADER_WINDOW = 5;
const HEADER_NEEDLES = [
  "SPDX-License-Identifier: MPL-2.0",
  "This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.",
  "You can obtain one at https://mozilla.org/MPL/2.0/.",
] as const;
const PUBLISHED_LICENCE = "MPL-2.0";

/** A crate or package reduced to what the published-set rules read. */
type Member = {
  readonly name: string;
  /** Publishable crate (`publish` not false) or package without `"private": true`. */
  readonly open: boolean;
  /** The term reported when a member outside the published set is open. */
  readonly openTerm: "publish" | "private";
  readonly license: string | null;
  /** The licence expression a published member must declare. */
  readonly requiredLicence: string;
  readonly repository: string | null;
  readonly dir: string;
};

const crateMember = (crate: ScanCrate): Member => ({
  name: crate.name,
  open: crate.publishable,
  openTerm: "publish",
  license: crate.license,
  requiredLicence: PUBLISHED_LICENCE,
  repository: crate.repository,
  dir: crate.dir,
});

const packageMember = (pkg: ScanPackage, licences: ReadonlyMap<string, string>): Member => ({
  name: pkg.name,
  open: !pkg.private,
  openTerm: "private",
  license: pkg.license,
  requiredLicence: licences.get(pkg.name) ?? PUBLISHED_LICENCE,
  repository: pkg.repositoryUrl,
  dir: pkg.dir,
});

/** The workspace members whose name is in the published set. */
const setMembers = (members: readonly Member[], setNames: readonly string[]): Member[] =>
  members.filter((member) => setNames.includes(member.name));

/** First line (1-based) holding each term, as a case-sensitive substring. */
const substringFindings = (
  path: string,
  lines: readonly string[],
  needles: readonly string[],
  rule: "private-path" | "private-app-name",
): Finding[] =>
  needles.flatMap((term): Finding[] => {
    const index = lines.findIndex((line) => line.includes(term));
    return index < 0 ? [] : [{ path, line: index + 1, rule, term }];
  });

const sha256Hex = (text: string): string => createHash("sha256").update(text).digest("hex");

/** The lower-case words of a line plus every non-empty `-`-separated part of each word. */
const lineTokens = (line: string): string[] =>
  // Stryker disable next-line ArrayDeclaration: fallback only for token-less lines; the injected token has capitals and a space, never a lower-case denylisted word
  (line.toLowerCase().match(WORD) ?? []).flatMap((word) => [
    word,
    ...word.split("-").filter((part) => part !== ""),
  ]);

/** Each line holding a token whose digest is denylisted; the name itself is never reported. */
const denylistFindings = (
  path: string,
  lines: readonly string[],
  denylist: ReadonlySet<string>,
): Finding[] =>
  lines.flatMap((line, index): Finding[] =>
    lineTokens(line).some((token) => denylist.has(sha256Hex(token)))
      ? [{ path, line: index + 1, rule: "denylisted-name" }]
      : [],
  );

const hasHeader = (lines: readonly string[]): boolean => {
  const window = lines.slice(0, HEADER_WINDOW);
  return HEADER_NEEDLES.every((needle) => window.some((line) => line.includes(needle)));
};

const headerFindings = (
  path: string,
  lines: readonly string[],
  extensions: readonly string[],
): Finding[] => {
  const isSource = extensions.some((extension) => path.endsWith(extension));
  return isSource && !hasHeader(lines) ? [{ path, rule: "licence-header" }] : [];
};

/** Header rule always; term rules unless the path is in `termExcludedPaths`. */
const fileFindings = (
  file: ScanFile,
  terms: BoundaryTerms,
  denylist: ReadonlySet<string>,
): Finding[] => {
  const lines = file.text.split(LINE_BREAK);
  const header = headerFindings(file.path, lines, terms.headerExtensions);
  if (terms.termExcludedPaths.includes(file.path)) return header;
  return [
    ...header,
    ...substringFindings(file.path, lines, terms.privatePaths, "private-path"),
    ...substringFindings(file.path, lines, terms.privateAppNames, "private-app-name"),
    ...denylistFindings(file.path, lines, denylist),
  ];
};

/** A published directory whose `LICENSE` is missing or not byte-identical to the root one. */
const licenceFileFindings = (
  published: readonly Member[],
  licenses: readonly ScanLicense[],
): Finding[] =>
  published
    .filter((member) => !licenses.some((entry) => entry.dir === member.dir && entry.sameAsRoot))
    .map((member): Finding => ({ path: `${member.dir}/LICENSE`, rule: "package-licence-file" }));

/** A repository URL without a leading `git+` and a trailing `.git`. */
const normalizedRepository = (url: string | null): string | null =>
  url === null ? null : url.replace(/^git\+/, "").replace(/\.git$/, "");

type MemberCheck = {
  readonly term: "membership" | "license" | "repository";
  readonly passes: (member: Member, repository: string) => boolean;
};

const MEMBER_CHECKS: readonly MemberCheck[] = [
  { term: "membership", passes: (member) => member.open },
  { term: "license", passes: (member) => member.license === member.requiredLicence },
  {
    term: "repository",
    passes: (member, repository) => normalizedRepository(member.repository) === repository,
  },
];

const setFinding = (name: string, term: string): Finding => ({
  path: name,
  rule: "published-set",
  term,
});

/** The failed checks of one published-set name; an absent name fails `membership`. */
const setNameFindings = (name: string, member: Member | undefined, repository: string): Finding[] =>
  member === undefined
    ? [setFinding(name, "membership")]
    : MEMBER_CHECKS.filter((check) => !check.passes(member, repository)).map((check) => ({
        ...setFinding(name, check.term),
        ...(check.term === "license" ? { expected: member.requiredLicence } : {}),
      }));

/** Open members outside the set, then the checks of every name of the set. */
const publishedSetFindings = (
  members: readonly Member[],
  setNames: readonly string[],
  repository: string,
): Finding[] => [
  ...members
    .filter((member) => member.open && !setNames.includes(member.name))
    .map((member) => setFinding(member.name, member.openTerm)),
  ...setNames.flatMap((name) =>
    setNameFindings(
      name,
      members.find((member) => member.name === name),
      repository,
    ),
  ),
];

const codepointOf = (char: string): number => char.codePointAt(0) ?? 0;

/** Codepoint order (not UTF-16 code units): the first differing codepoint decides, then length. */
const compareText = (left: string, right: string): number => {
  const a = Array.from(left, codepointOf);
  const b = Array.from(right, codepointOf);
  // Stryker disable next-line MethodExpression: past the shared length one side is ?? 0 and the other a codepoint >= 0, so the sign equals a.length - b.length
  const shared = Math.min(a.length, b.length);
  // Stryker disable next-line EqualityOperator: one extra index compares ?? 0 with a codepoint >= 0, so the sign equals a.length - b.length
  for (let at = 0; at < shared; at += 1) {
    const difference = (a[at] ?? 0) - (b[at] ?? 0);
    if (difference !== 0) return difference;
  }
  return a.length - b.length;
};

/** By path, `line ?? 0`, rule, `term ?? ""`. */
const compareFindings = (left: Finding, right: Finding): number =>
  compareText(left.path, right.path) ||
  (left.line ?? 0) - (right.line ?? 0) ||
  compareText(left.rule, right.rule) ||
  // Stryker disable next-line StringLiteral: reached only on a path/line/rule tie with a missing term; term-less ties share the dedupe key, so it never decides an order
  compareText(left.term ?? "", right.term ?? "");

const findingKey = (finding: Finding): string =>
  JSON.stringify([finding.path, finding.rule, finding.term ?? null, finding.line ?? null]);

/** One finding per (path, rule, term, line), sorted. */
const uniqueSorted = (findings: readonly Finding[]): Finding[] =>
  [...new Map(findings.map((finding) => [findingKey(finding), finding])).values()].toSorted(
    compareFindings,
  );

/** The boundary findings of one tree snapshot. */
export function scan(input: ScanInput): Finding[] {
  const { terms } = input;
  const crates = input.crates.map(crateMember);
  const licences: ReadonlyMap<string, string> = new Map(Object.entries(terms.packageLicences));
  const packages = input.packages.map((pkg) => packageMember(pkg, licences));
  const denylist: ReadonlySet<string> = new Set(terms.denylistSha256);
  const published = [
    ...setMembers(crates, terms.publishedCrates),
    ...setMembers(packages, terms.publishedPackages),
  ];
  return uniqueSorted([
    ...input.files.flatMap((file) => fileFindings(file, terms, denylist)),
    ...licenceFileFindings(published, input.licenses),
    ...publishedSetFindings(crates, terms.publishedCrates, terms.repository),
    ...publishedSetFindings(packages, terms.publishedPackages, terms.repository),
  ]);
}
