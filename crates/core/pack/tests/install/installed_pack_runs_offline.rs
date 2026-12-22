// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Installed pack runs offline": expiry applies to acquisition
//! only, so a pack installed with metadata acquired while it was current keeps loading through
//! `verify_pack`, which takes no clock and no network port, after that metadata has expired.

use nolishido_trust::{
    AcquisitionContext, AwsLcSha256, InMemorySeenVersions, MetadataKind, MinimumVersions,
    PublisherId, RoleKeys, TrustError, verify_publishers_list,
};

use crate::edited_sample_pack::signed_sample_pack_with;
use crate::fake_clock::FakeClock;
use crate::publishers_list_payload::publishers_list_text;
use crate::recorded_pack::{load, sample_record};
use crate::sample_pack::SAMPLE_PUBLISHER_ID;
use crate::signed_envelope::{PUBLISHERS_LIST_PAYLOAD_TYPE, signed_text_by, with_fake_algorithms};
use crate::trusted_root::{METADATA_EXPIRES_AT, NolishidoRoles};
use crate::valid_chain::ValidChain;

/// Acquires the publishers list of the valid chain again, through a new acquisition context whose
/// clock reads its `expires_at`, and returns the sample publisher's keys read from the same list,
/// verified (signatures only, no clock) against the Nolishido root. The outer error is a fixture
/// failure (the root or the list does not verify, or the publisher is not listed).
fn reacquire_at_expiry() -> Result<(Result<(), TrustError>, RoleKeys), TrustError> {
    let roles = NolishidoRoles::seeded();
    let trust_roots = roles.trust_roots()?;
    let root = trust_roots.primary().root();
    let envelope = signed_text_by(
        &roles.publishers,
        PUBLISHERS_LIST_PAYLOAD_TYPE,
        &publishers_list_text(),
    );
    let verified = with_fake_algorithms(|algorithms| {
        verify_publishers_list(envelope.as_bytes(), root, algorithms, &AwsLcSha256)
    })?;
    let publisher_keys = verified
        .require_publisher(&PublisherId::new(SAMPLE_PUBLISHER_ID.to_owned()))?
        .keys()
        .clone();
    let clock = FakeClock::at(METADATA_EXPIRES_AT);
    let no_version_seen = InMemorySeenVersions::default();
    let context =
        AcquisitionContext::new(&clock, &no_version_seen, MinimumVersions::new(None, None));
    let reacquired = verified.acquire(root, &context).map(|_| ());
    Ok((reacquired, publisher_keys))
}

#[test]
fn installed_pack_loads_offline_after_expiry() {
    // GIVEN a pack installed with metadata acquired at `expires_at - 1` (the valid chain).
    let envelope = signed_sample_pack_with(|_| {}).expect("the sample manifest is a JSON object");
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");
    let installed = chain
        .install(&envelope)
        .expect("the pack installs with current metadata");

    // WHEN, at `expires_at`, acquiring that metadata again is refused, and the installed envelope is
    // loaded with its record, the publisher's keys, no clock and no network port.
    let (reacquired, publisher_keys) =
        reacquire_at_expiry().expect("the valid chain's publishers list verifies again");
    let record = sample_record(&envelope).expect("the SHA-256 of the envelope is available");
    let loaded = load(&record, &envelope, &publisher_keys, &AwsLcSha256);

    // THEN the acquisition is refused as expired (the Nolishido root shares that `expires_at` and is
    // checked first by the gate) and the pack loads as the one installed.
    assert!(
        matches!(reacquired, Err(TrustError::Expired(MetadataKind::Root))),
        "expected acquisition refused as expired, got {reacquired:?}"
    );
    let loaded = loaded.expect("expected the installed pack to load after expiry");
    assert_eq!(
        loaded.id(),
        installed.full_id().id(),
        "the loaded pack is the installed pack id"
    );
    assert_eq!(
        loaded.version(),
        installed.version(),
        "the loaded pack is the installed version"
    );
}
