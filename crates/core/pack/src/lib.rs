// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Pack facade: the pack format and the install checks over the trust chain.

mod adapters;
mod domain;

pub use adapters::{PublisherKeyPair, install, parse_catalog, validate_pack, verify_pack};
pub use domain::{
    Catalog, CatalogError, EntryField, InstallMetadata, InstallPorts, InstallRequest,
    InstalledPack, Oversize, PackError, Section, VerifiedPack,
};
