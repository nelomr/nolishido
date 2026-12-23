// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Size limits": the pack total of 25 MiB measured on the envelope bytes
//! and the 5 MiB per asset measured on its decoded bytes, MiB = 2^20; exactly the limit is
//! accepted, one byte more is refused. Each pack is signed by the sample publisher and listed in
//! the valid chain with its size and hash, except the one whose scenario leaves it unlisted:
//! the total is checked before the registry entry is looked up.

use nolishido_pack::{Oversize, PackError};
use nolishido_trust::InMemorySeenVersions;

use crate::acquired_chain::AcquiredChain;
use crate::registry_index_payload::ListedPack;
use crate::sample_pack::SAMPLE_PACK_VERSION;
use crate::sized_pack::{decoded_asset_len, signed_pack_of_length, signed_pack_with_asset};
use crate::valid_chain::ValidChain;

/// 25 MiB: the pack total limit.
const PACK_LIMIT: usize = 26_214_400;

/// 5 MiB: the per-asset limit, on decoded bytes.
const ASSET_LIMIT: usize = 5_242_880;

#[test]
fn oversized_pack_is_refused() {
    let envelope =
        signed_pack_of_length(PACK_LIMIT + 1).expect("the sample manifest is a JSON object");
    assert_eq!(
        envelope.len(),
        PACK_LIMIT + 1,
        "the envelope is 25 MiB plus one byte"
    );
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");

    let result = chain.install(&envelope);

    assert!(
        matches!(
            result,
            Err(PackError::Oversized {
                limit: Oversize::Pack,
                ..
            })
        ),
        "expected Oversized(Pack), got {result:?}"
    );
}

#[test]
fn oversized_pack_that_is_not_listed_is_refused_as_oversized() {
    let envelope =
        signed_pack_of_length(PACK_LIMIT + 1).expect("the sample manifest is a JSON object");
    assert_eq!(
        envelope.len(),
        PACK_LIMIT + 1,
        "the envelope is 25 MiB plus one byte"
    );
    // The registry index lists the envelope only under another pack id, not under the sample pack
    // id the install requests.
    let chain = AcquiredChain::listing(&ListedPack {
        id: "other-pack",
        version: SAMPLE_PACK_VERSION,
        envelope: &envelope,
    })
    .expect("the registry index lists only another pack");

    let result = chain.install(&envelope, &InMemorySeenVersions::default());

    assert!(
        matches!(
            result,
            Err(PackError::Oversized {
                limit: Oversize::Pack,
                ..
            })
        ),
        "expected Oversized(Pack), not Revoked, got {result:?}"
    );
}

#[test]
fn pack_of_exactly_25_mib_is_accepted() {
    let envelope = signed_pack_of_length(PACK_LIMIT).expect("the sample manifest is a JSON object");
    assert_eq!(envelope.len(), PACK_LIMIT, "the envelope is exactly 25 MiB");
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");

    let result = chain.install(&envelope);

    assert!(
        result.is_ok(),
        "expected the install accepted, got {result:?}"
    );
}

#[test]
fn oversized_asset_is_refused() {
    let envelope =
        signed_pack_with_asset(ASSET_LIMIT + 1).expect("the sample manifest is a JSON object");
    assert_eq!(
        decoded_asset_len(&envelope, "logo"),
        Some(ASSET_LIMIT + 1),
        "the asset is 5 MiB plus one decoded byte"
    );
    assert!(envelope.len() < PACK_LIMIT, "the envelope is under 25 MiB");
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");

    let result = chain.install(&envelope);

    assert!(
        matches!(
            result,
            Err(PackError::Oversized {
                limit: Oversize::Asset,
                ..
            })
        ),
        "expected Oversized(Asset), got {result:?}"
    );
}

#[test]
fn asset_of_exactly_5_mib_is_accepted() {
    let envelope =
        signed_pack_with_asset(ASSET_LIMIT).expect("the sample manifest is a JSON object");
    assert_eq!(
        decoded_asset_len(&envelope, "logo"),
        Some(ASSET_LIMIT),
        "the asset is exactly 5 MiB of decoded bytes"
    );
    assert!(envelope.len() < PACK_LIMIT, "the envelope is under 25 MiB");
    let chain = ValidChain::listing(&envelope).expect("the valid chain lists the pack");

    let result = chain.install(&envelope);

    assert!(
        result.is_ok(),
        "expected the install accepted, got {result:?}"
    );
}
