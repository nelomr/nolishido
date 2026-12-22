// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! An update check after the root chain walk: `walk_root_chain` from the trust roots over a release
//! source, whose refusal aborts the check, then `verify_release` against the trusted primary root;
//! and the version of that root.

use nolishido_trust::{AwsLcSha256, TrustRoots};
use nolishido_updater::{UpdaterError, VerifiedRelease, VerifiedUpdate, walk_root_chain};

use crate::fake_release_source::FakeReleaseSource;
use crate::release_pair::ReleasePair;
use crate::signed_envelope::with_fake_algorithms;
use crate::update_check::UpdateCheck;

/// The update that the check of `pair` at `now` offers after walking the root chain `source` serves
/// from `roots`.
pub fn checked_after_walk(
    roots: &mut TrustRoots,
    source: &FakeReleaseSource,
    pair: &ReleasePair,
    now: u64,
) -> Result<VerifiedUpdate, UpdaterError> {
    release_after_walk(roots, source, &UpdateCheck::of(pair), now)
        .and_then(VerifiedRelease::into_update)
}

/// What `check` at `now` answers after walking the root chain `source` serves from `roots`: a
/// verified release is a confirmed check, a refusal a failed one.
pub fn release_after_walk(
    roots: &mut TrustRoots,
    source: &FakeReleaseSource,
    check: &UpdateCheck,
    now: u64,
) -> Result<VerifiedRelease, UpdaterError> {
    let (_rotated, walked) =
        with_fake_algorithms(|algorithms| walk_root_chain(roots, source, algorithms, &AwsLcSha256));
    walked?;
    check.release_verified_against(roots.primary(), now)
}

/// The root metadata version of the trusted primary root of `roots`.
pub fn primary_version(roots: &TrustRoots) -> u64 {
    roots.primary().root().version().get()
}
