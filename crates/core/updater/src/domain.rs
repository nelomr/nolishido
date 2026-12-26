// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Pure update rules: no I/O, no clock, no framework.

mod artifact_check;
mod check_run;
mod checked_artifact;
mod newest_roots_error;
mod offer_match;
mod release_expiry;
mod release_location;
mod release_manifest;
mod release_source_error;
mod release_target;
mod release_version;
mod root_chain_file_error;
mod running_target;
mod shown_notes;
mod target_key;
mod timestamp_binding;
mod timestamp_document;
mod update_record;
mod updater_error;
mod verified_release;
mod verified_roots;
mod verified_update;
mod version_floor;

pub use artifact_check::check_artifact;
pub(crate) use check_run::{CheckRun, NextCheck};
pub use checked_artifact::CheckedArtifact;
pub use newest_roots_error::NewestRootsError;
pub(crate) use offer_match::require_offer_match;
pub(crate) use release_expiry::{require_fresh, require_root_fresh};
pub use release_location::ReleaseLocation;
pub use release_manifest::ReleaseManifest;
pub use release_source_error::ReleaseSourceError;
pub use release_target::ReleaseTarget;
pub use release_version::ReleaseVersion;
pub use root_chain_file_error::RootChainFileError;
pub(crate) use running_target::running_target;
pub use target_key::TargetKey;
pub(crate) use timestamp_binding::require_binding;
pub use timestamp_document::TimestampDocument;
pub use update_record::UpdateRecord;
pub use updater_error::UpdaterError;
pub use verified_release::VerifiedRelease;
pub use verified_roots::VerifiedRoots;
pub use verified_update::VerifiedUpdate;
pub(crate) use version_floor::{require_newer, require_not_older};
