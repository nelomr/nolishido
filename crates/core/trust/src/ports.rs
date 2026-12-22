// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Ports the domain depends on: clock, seen versions, signature algorithms and digests.

use crate::domain::{
    AlgorithmId, DigestUnavailable, SeenVersionsUnavailable, Timestamp, Version, VersionedItem,
};

/// Source of the current time. The acquisition context reads it once, when an update begins, and
/// judges every expiry of that update at that instant.
pub trait Clock {
    /// The current time; the domain never reads a clock itself.
    fn now(&self) -> Timestamp;
}

/// Record of the highest version seen per trust root: of each metadata kind under each key that signed
/// it, and of each full pack id, whoever signed the pack and under each key that signed it. The
/// acquisition gate and the install of a pack read the versions of the current keys of a role or
/// publisher for the anti-rollback floor and, once they accept, write one for each key that signed.
pub trait SeenVersions {
    /// The highest version recorded for `item`, `None` when none was seen.
    ///
    /// # Errors
    ///
    /// [`SeenVersionsUnavailable`] when the adapter cannot read its record.
    fn highest(&self, item: &VersionedItem) -> Result<Option<Version>, SeenVersionsUnavailable>;

    /// Records `version` for `item`; the gate calls it only after acceptance. The adapter keeps the
    /// maximum (a lower version leaves the record unchanged), as calls may arrive out of order.
    ///
    /// # Errors
    ///
    /// [`SeenVersionsUnavailable`] when the adapter cannot write its record.
    fn record(&self, item: &VersionedItem, version: Version)
    -> Result<(), SeenVersionsUnavailable>;
}

/// Verifies signatures of one algorithm id; one adapter per algorithm, so adding an algorithm is a
/// new adapter (crypto agility).
pub trait SignatureAlgorithm {
    /// The algorithm id this adapter verifies.
    fn id(&self) -> AlgorithmId;

    /// `true` only for a valid signature; any failure (malformed key or signature, host error,
    /// non-boolean host answer) is `false`, so the domain alone chooses the refusal error.
    fn verify(&self, public_key: &[u8], message: &[u8], signature: &[u8]) -> bool;
}

/// Computes the digests the trust module compares: the SHA-256 of a pinned publishers list, of key
/// ids and of root ids.
pub trait Digest {
    /// SHA-256 (FIPS 180-4) of `data`.
    ///
    /// # Errors
    ///
    /// [`DigestUnavailable`] when the adapter cannot compute it (the wasm host is missing, throws,
    /// answers asynchronously or answers anything but 32 bytes).
    fn sha256(&self, data: &[u8]) -> Result<[u8; 32], DigestUnavailable>;
}
