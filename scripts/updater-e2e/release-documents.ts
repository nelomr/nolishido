// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

// The payloads of the updater end-to-end release, as compact UTF-8 JSON, and the update response the
// updater plugin fetches: assembled from their inputs, nothing read, generated or signed here.

/** The payload types the trust crate reserves for the `root`, `release` and `timestamp` roles. */
export const ROOT_PAYLOAD_TYPE = "application/vnd.nolishido.root+json";
export const RELEASE_MANIFEST_PAYLOAD_TYPE = "application/vnd.nolishido.release-manifest+json";
export const TIMESTAMP_PAYLOAD_TYPE = "application/vnd.nolishido.timestamp+json";

/** The test root's metadata version: the first one, so the root chain walk finds no next root. */
const ROOT_VERSION = 1;

/** The public half of a key, as the root metadata lists it (standard padded base64). */
export interface ListedKey {
  readonly keyid: string;
  readonly ed25519: string;
  readonly ml_dsa_65: string;
}

/** The keys the test root delegates to: `root` for itself, `operations` for the other roles. */
export interface RootKeys {
  readonly root: ListedKey;
  readonly operations: ListedKey;
  readonly timestamp: ListedKey;
}

/** The one artifact of the release, for the running platform's target key. */
export interface ReleaseArtifact {
  readonly targetKey: string;
  readonly url: string;
  readonly sha256: string;
  readonly size: number;
}

/** What the release manifest states. */
export interface ReleaseManifestFacts {
  readonly version: string;
  readonly artifact: ReleaseArtifact;
  readonly minisignPublicKey: string;
  readonly publishedAt: number;
  readonly expiresAt: number;
}

/** What the update response offers. */
export interface UpdateOffer {
  readonly version: string;
  readonly artifact: ReleaseArtifact;
  readonly signature: string;
  readonly releaseManifest: unknown;
}

const encoded = (value: unknown): Uint8Array => new TextEncoder().encode(JSON.stringify(value));

/** One role of the root metadata: the single `key`, threshold 1. */
const singleKeyRole = (key: ListedKey): { keys: readonly ListedKey[]; threshold: number } => ({
  keys: [key],
  threshold: 1,
});

/** The root metadata payload delegating the six primary roles, expiring at `expiresAt` (seconds). */
export function rootPayload(keys: RootKeys, expiresAt: number): Uint8Array {
  return encoded({
    version: ROOT_VERSION,
    expires_at: expiresAt,
    roles: {
      root: singleKeyRole(keys.root),
      publishers: singleKeyRole(keys.operations),
      registry: singleKeyRole(keys.operations),
      release: singleKeyRole(keys.operations),
      licence: singleKeyRole(keys.operations),
      timestamp: singleKeyRole(keys.timestamp),
    },
  });
}

/** The release manifest payload listing the one artifact, without notes. */
export function releaseManifestPayload(facts: ReleaseManifestFacts): Uint8Array {
  const { targetKey, url, sha256, size } = facts.artifact;
  return encoded({
    version: facts.version,
    targets: { [targetKey]: { url, sha256, size } },
    minisign_public_key: facts.minisignPublicKey,
    published_at: facts.publishedAt,
    expires_at: facts.expiresAt,
  });
}

/** The timestamp payload binding the release manifest payload whose SHA-256 is `manifestSha256`. */
export function timestampPayload(
  manifestSha256: string,
  version: string,
  expiresAt: number,
): Uint8Array {
  return encoded({ manifest_sha256: manifestSha256, version, expires_at: expiresAt });
}

/**
 * The update response in the updater plugin's format, carrying the release manifest envelope as its
 * `release_manifest` member.
 */
export function updateResponse(offer: UpdateOffer): string {
  const { targetKey, url } = offer.artifact;
  return `${JSON.stringify({
    version: offer.version,
    platforms: { [targetKey]: { url, signature: offer.signature } },
    release_manifest: offer.releaseManifest,
  })}\n`;
}
