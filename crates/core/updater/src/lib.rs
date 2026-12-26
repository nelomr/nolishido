// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Updater facade: release manifest verification, root chain walk, artifact check, and the trust
//! roots of the app for its other parts.

mod adapters;
mod domain;
mod ports;

pub use adapters::{
    ReleaseCheck, RootChain, UpdaterConfig, init, load_trust_roots, verify_release, walk_root_chain,
};
pub use domain::{
    CheckedArtifact, NewestRootsError, ReleaseLocation, ReleaseManifest, ReleaseSourceError,
    ReleaseTarget, ReleaseVersion, RootChainFileError, TargetKey, TimestampDocument, UpdateRecord,
    UpdaterError, VerifiedRelease, VerifiedRoots, VerifiedUpdate, check_artifact,
};
pub use ports::{ReleaseSource, RootChainFile, UpdatePrompt};
