// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Size of trust metadata is limited", its root metadata scenarios: correctly signed
//! envelopes brought to an exact size by spaces after their JSON. The import of a third-party root
//! over the limit is asserted with the root import.

use nolishido_trust::TrustRoots;

use crate::listed_trust_roots::{listed_versions, rotate_in_list};
use crate::root_payload::{PrimaryRoles, ROOT_PAYLOAD_TYPE, signed_by, verify, with_spaces_to};

#[test]
fn root_metadata_over_the_limit_is_refused() {
    let (old, new) = (PrimaryRoles::primary(), PrimaryRoles::successor());
    let first = old.signed_by_root(ROOT_PAYLOAD_TYPE, old.payload_at(1));
    let rotation = signed_by(
        &[&old.root, &new.root],
        ROOT_PAYLOAD_TYPE,
        new.payload_at(2),
    );
    let mut trust_roots = verify(&first)
        .and_then(TrustRoots::new)
        .expect("the list of trust roots holds the primary root");
    let primary_id = trust_roots.primary().root().id().clone();
    let before = listed_versions(&trust_roots);

    let as_the_first_root = verify(&with_spaces_to(1_048_577, first)).map(drop);
    let as_a_rotation = rotate_in_list(
        &mut trust_roots,
        &primary_id,
        &with_spaces_to(1_048_577, rotation),
    )
    .map(drop);

    assert_eq!(
        [as_the_first_root, as_a_rotation].map(|result| result.map_err(|error| error.code())),
        [Err("Oversized.Root"), Err("Oversized.Root")]
    );
    assert_eq!(
        listed_versions(&trust_roots),
        before,
        "the trusted roots do not change"
    );
}

#[test]
fn root_metadata_at_the_limit_is_accepted() {
    let roles = PrimaryRoles::primary();
    let envelope = roles.signed_by_root(ROOT_PAYLOAD_TYPE, roles.payload());

    let result = verify(&with_spaces_to(1_048_576, envelope)).map(drop);

    assert_eq!(result.map_err(|error| error.code()), Ok(()));
}
