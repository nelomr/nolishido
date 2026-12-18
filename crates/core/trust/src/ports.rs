// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Ports the domain depends on: clock, seen versions, signature algorithms and digests.

use crate::domain::{
    AlgorithmId, DigestUnavailable, SeenVersionsUnavailable, Timestamp, Version, VersionedItem,
};

pub trait Clock {
    /// The current time; the domain never reads a clock itself.
    fn now(&self) -> Timestamp;
}

pub trait SeenVersions {
    /// The highest version recorded for `item`, `None` when none was seen.
    ///
    /// # Errors
    ///
    /// [`SeenVersionsUnavailable`] when the adapter cannot read its record.
    fn highest(&self, item: &VersionedItem) -> Result<Option<Version>, SeenVersionsUnavailable>;

    /// Records `version` for `item`; the gate calls it only after acceptance. The adapter keeps the
    /// maximum (a lower version leaves the record unchanged), as calls may arrive out of order (G22).
    ///
    /// # Errors
    ///
    /// [`SeenVersionsUnavailable`] when the adapter cannot write its record.
    fn record(&self, item: &VersionedItem, version: Version)
    -> Result<(), SeenVersionsUnavailable>;
}

pub trait SignatureAlgorithm {
    /// The algorithm id this adapter verifies.
    fn id(&self) -> AlgorithmId;

    /// `true` only for a valid signature; any failure (malformed key or signature, host error,
    /// non-boolean host answer) is `false`, so the domain alone chooses the refusal error.
    fn verify(&self, public_key: &[u8], message: &[u8], signature: &[u8]) -> bool;
}

pub trait Digest {
    /// SHA-256 (FIPS 180-4) of `data`.
    ///
    /// # Errors
    ///
    /// [`DigestUnavailable`] when the adapter cannot compute it (the wasm host is missing, throws,
    /// answers asynchronously or answers anything but 32 bytes).
    fn sha256(&self, data: &[u8]) -> Result<[u8; 32], DigestUnavailable>;
}
