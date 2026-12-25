// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Vault requirement "Invalid ids are refused", through the public constructors of
//! `TrustDomainId`, `FileId`, `BundleId` and `SigningKeyName`. Covered: scenarios "Invalid trust domain
//! id is refused", "Invalid file id is refused", "Invalid bundle id is refused" and "Invalid name of a
//! signing key is refused".

mod invalid_bundle_id_is_refused;
mod invalid_file_id_is_refused;
mod invalid_name_of_a_signing_key_is_refused;
mod invalid_trust_domain_id_is_refused;
