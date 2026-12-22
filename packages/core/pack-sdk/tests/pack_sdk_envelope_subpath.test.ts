// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Requirement "Pack SDK envelope subpath assembles an envelope on any host" (pack-authoring): the
// built `@nolishido/pack-sdk/envelope` imports no `node:*` module. The package is built
// with the `vp pack` step of its own `build` script into a temporary directory; the module
// specifiers of the import and export statements of `envelope.mjs`, `envelope.d.mts` and every
// chunk they import are checked, not their raw text (a doc comment may name `node:*`).
// Requirement "Repeated signature is not assembled" (pack-authoring): `assembleEnvelope` refuses two
// signatures with the same algorithm and key id.

import { execFileSync } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { isBuiltin } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { parseSync } from "vite-plus";
import { describe, expect, it } from "vite-plus/test";

import { assembleEnvelope, type EnvelopeSignature } from "../src/envelope.ts";

const PACKAGE_DIR = new URL("../", import.meta.url);
const PACKAGE_JSON = new URL("../package.json", import.meta.url);
const VP_BIN = new URL("../node_modules/vite-plus/bin/vp", import.meta.url);

/** The subpath's built entry files, relative to the output directory. */
const SUBPATH_ENTRIES = ["envelope.mjs", "envelope.d.mts"] as const;

const RELATIVE_SPECIFIER = /^\.\.?\//u;

/** One module specifier of an import or export statement, and the built file it appears in. */
interface BuiltImport {
  readonly file: string;
  readonly specifier: string;
}

function isPlainObject(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** The arguments of the `vp pack` step of the package's `build` script. */
function packArguments(): string[] {
  const manifest: unknown = JSON.parse(readFileSync(PACKAGE_JSON, "utf8"));
  const scripts = isPlainObject(manifest) ? manifest.scripts : undefined;
  const build = isPlainObject(scripts) ? scripts.build : undefined;
  if (typeof build !== "string") {
    throw new TypeError("package.json: no build script");
  }
  const step = build
    .split("&&")
    .map((command) => command.trim())
    .find((command) => command.startsWith("vp pack "));
  if (step === undefined) {
    throw new Error("package.json: the build script runs no vp pack step");
  }
  return step.split(/\s+/u).slice(1);
}

/** Builds the package's JavaScript and declarations with its own `vp pack` step into `outDir`. */
function buildInto(outDir: string): void {
  execFileSync(process.execPath, [fileURLToPath(VP_BIN), ...packArguments(), "--out-dir", outDir], {
    cwd: fileURLToPath(PACKAGE_DIR),
    stdio: "pipe",
  });
}

/** The module specifiers of the import and export statements of the built file `name`. */
function statementSpecifiers(name: string, text: string): string[] {
  const { errors, module } = parseSync(name, text);
  expect(errors, `${name}: parse errors`).toEqual([]);
  const imported = module.staticImports.map(({ moduleRequest }) => moduleRequest.value);
  const reexported = module.staticExports.flatMap(({ entries }) =>
    entries.flatMap(({ moduleRequest }) => (moduleRequest === null ? [] : [moduleRequest.value])),
  );
  return [...imported, ...reexported];
}

/** The built files a relative `specifier` of a built file names: the chunk and its declarations. */
function chunkFiles(outDir: string, specifier: string): string[] {
  const chunk = join(outDir, specifier);
  expect(existsSync(chunk), `chunk ${specifier} is built`).toBe(true);
  const declarations = chunk.replace(/\.mjs$/u, ".d.mts");
  return declarations !== chunk && existsSync(declarations) ? [chunk, declarations] : [chunk];
}

/** Every import of the subpath entries and of the chunks they import, transitively. */
function subpathImports(outDir: string): BuiltImport[] {
  const pending: string[] = SUBPATH_ENTRIES.map((entry) => join(outDir, entry));
  const read = new Set<string>();
  const imports: BuiltImport[] = [];
  for (let file = pending.pop(); file !== undefined; file = pending.pop()) {
    if (read.has(file)) {
      continue;
    }
    read.add(file);
    const name = file.slice(outDir.length + 1);
    const specifiers = statementSpecifiers(name, readFileSync(file, "utf8"));
    imports.push(...specifiers.map((specifier) => ({ file: name, specifier })));
    const relative = specifiers.filter((specifier) => RELATIVE_SPECIFIER.test(specifier));
    pending.push(...relative.flatMap((specifier) => chunkFiles(outDir, specifier)));
  }
  return imports;
}

/** Whether `specifier` names a Node built-in module. */
function isNodeModule(specifier: string): boolean {
  return specifier.startsWith("node:") || isBuiltin(specifier);
}

describe("Pack SDK envelope subpath assembles an envelope on any host", () => {
  it("Envelope subpath imports no Node module", { timeout: 60_000 }, () => {
    const outDir = mkdtempSync(join(tmpdir(), "pack-sdk-envelope-"));
    try {
      buildInto(outDir);
      for (const entry of SUBPATH_ENTRIES) {
        expect(existsSync(join(outDir, entry)), `${entry} is built`).toBe(true);
      }

      const imports = subpathImports(outDir);

      const nodeImports = imports.filter(({ specifier }) => isNodeModule(specifier));
      expect(nodeImports.map(({ file, specifier }) => `${file}: ${specifier}`)).toEqual([]);
    } finally {
      rmSync(outDir, { recursive: true, force: true });
    }
  });
});

describe("Repeated signature is not assembled", () => {
  it("Envelope with a repeated signature is not assembled", () => {
    const keyid = "21".repeat(32);
    const ed25519: EnvelopeSignature = { alg: "ed25519", keyid, sig: new Uint8Array(64) };
    const mlDsa65: EnvelopeSignature = { alg: "ml-dsa-65", keyid, sig: new Uint8Array(3309) };
    const anotherEd25519: EnvelopeSignature = { ...ed25519, sig: new Uint8Array(64).fill(1) };
    const payload = new TextEncoder().encode("test payload");

    const assemble = (): Uint8Array =>
      assembleEnvelope("application/vnd.nolishido.pack+json", payload, [
        ed25519,
        mlDsa65,
        anotherEd25519,
      ]);

    expect(assemble).toThrow(TypeError);
    expect(assemble).toThrow(/^signatures\b/u);
    expect(assemble).toThrow("ed25519");
    expect(assemble).toThrow(keyid);
  });
});
