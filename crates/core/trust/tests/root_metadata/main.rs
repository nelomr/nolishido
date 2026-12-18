// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Root metadata scenarios, verified through `verify_root` with fake signature algorithms and
//! seeded fake keys, and rotated through `VerifiedRoot::rotate`. Covered: root metadata lists roles
//! (trusted root, a role with fewer keys than its threshold, another payload type), unknown members
//! and non-object forms refused in root metadata, and root rotation N to N+1 (signed by both key
//! sets, only by the old root, only by the new root, skipping a version).

mod fake_signature_algorithm;
mod root_metadata_lists_roles;
mod root_payload;
mod root_rotation;
mod signing_key;
mod unknown_trust_metadata_members;
