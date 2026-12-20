#!/usr/bin/env node
// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// Writes the signed release of the updater end-to-end workflow into `--out-dir`, with throwaway keys
// generated in memory and discarded on exit (only public keys and signed documents are written):
//
// - `root.json`: the test root envelope the app reads at start, self-signed by its root key;
// - `timestamp.json`: the timestamp envelope binding the release manifest;
// - `latest-good.json`: the update response with the artifact's minisign signature;
// - `latest-bad.json`: the same response with the signature another minisign key made over the
//   same artifact bytes, so its size and hash still match the release manifest.
//
// Envelopes are assembled by the host-agnostic `@nolishido/pack-sdk/envelope` entry over `node:crypto`
// signatures of the pre-authentication encoding.
//
//   node scripts/updater-e2e/write-release.ts --version <x.y.z> --target-key <os-arch>
//     --artifact <path> --artifact-url <url> --signature <path> --bad-signature <path>
//     --minisign-public-key <path> --out-dir <path>
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import {
  RELEASE_MANIFEST_PAYLOAD_TYPE,
  ROOT_PAYLOAD_TYPE,
  TIMESTAMP_PAYLOAD_TYPE,
  releaseManifestPayload,
  rootPayload,
  timestampPayload,
  updateResponse,
  type ReleaseArtifact,
} from "./release-documents.ts";
import { requiredOptions } from "./required-options.ts";
import { freshKey, signedEnvelope } from "./test-trust-keys.ts";

const SECONDS_PER_DAY = 86_400;

const option = requiredOptions([
  "version",
  "target-key",
  "artifact",
  "artifact-url",
  "signature",
  "bad-signature",
  "minisign-public-key",
  "out-dir",
]);

const text = (path: string): string => readFileSync(path, "utf8").trim();

const sha256Hex = (bytes: Uint8Array): string => createHash("sha256").update(bytes).digest("hex");

/** The signed envelopes of the release, each one as its JSON bytes. */
interface SignedRelease {
  readonly root: Uint8Array;
  readonly releaseManifest: Uint8Array;
  readonly timestamp: Uint8Array;
}

/** The artifact at `--artifact`, served at `--artifact-url`, for `--target-key`. */
function releaseArtifact(): ReleaseArtifact {
  const bytes = readFileSync(option("artifact"));
  return {
    targetKey: option("target-key"),
    url: option("artifact-url"),
    sha256: sha256Hex(bytes),
    size: bytes.byteLength,
  };
}

/** The release signed with keys generated here; the root and the documents expire in days. */
function signedRelease(artifact: ReleaseArtifact, now: number): SignedRelease {
  const root = freshKey();
  const operations = freshKey();
  const timestamp = freshKey();
  const version = option("version");
  const rootKeys = {
    root: root.listed,
    operations: operations.listed,
    timestamp: timestamp.listed,
  };
  const manifest = releaseManifestPayload({
    version,
    artifact,
    minisignPublicKey: text(option("minisign-public-key")),
    publishedAt: now,
    expiresAt: now + SECONDS_PER_DAY,
  });
  const binding = timestampPayload(sha256Hex(manifest), version, now + SECONDS_PER_DAY);
  return {
    root: signedEnvelope(ROOT_PAYLOAD_TYPE, rootPayload(rootKeys, now + 7 * SECONDS_PER_DAY), root),
    releaseManifest: signedEnvelope(RELEASE_MANIFEST_PAYLOAD_TYPE, manifest, operations),
    timestamp: signedEnvelope(TIMESTAMP_PAYLOAD_TYPE, binding, timestamp),
  };
}

/** Writes the release's files into `--out-dir`. */
function writeRelease(): void {
  const artifact = releaseArtifact();
  const release = signedRelease(artifact, Math.floor(Date.now() / 1000));
  const releaseManifest: unknown = JSON.parse(new TextDecoder().decode(release.releaseManifest));
  const offer = { version: option("version"), artifact, releaseManifest };
  const outDir = option("out-dir");
  mkdirSync(outDir, { recursive: true });
  writeFileSync(join(outDir, "root.json"), release.root);
  writeFileSync(join(outDir, "timestamp.json"), release.timestamp);
  writeFileSync(
    join(outDir, "latest-good.json"),
    updateResponse({ ...offer, signature: text(option("signature")) }),
  );
  writeFileSync(
    join(outDir, "latest-bad.json"),
    updateResponse({ ...offer, signature: text(option("bad-signature")) }),
  );
}

writeRelease();
