// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The root chain of the app for its other parts: the roots in force, and the newest on request.

use std::sync::{Arc, PoisonError};

use nolishido_trust::SignatureAlgorithm;

use super::super::reqwest_release_source::ReqwestReleaseSource;
use super::super::root_chain_walk::WalkEnd;
use super::glue_state::{ALGORITHMS, GlueState};
use super::published_roots::PublishedRoots;
use super::root_chain_keeping::walk_keeping;
use crate::domain::{NewestRootsError, VerifiedRoots};
use crate::ports::ReleaseSource;

#[cfg(test)]
mod tests;

/// The root chain of the app, which only the updater walks and keeps. The plugin manages it:
/// `app.try_state::<RootChain>()`.
#[derive(Clone)]
pub struct RootChain {
    state: Arc<GlueState>,
    published: Arc<PublishedRoots>,
}

impl RootChain {
    /// The root chain that `state` walks and keeps.
    pub(super) fn new(state: Arc<GlueState>) -> Self {
        let trust = state.trust.lock().unwrap_or_else(PoisonError::into_inner);
        let published = Arc::clone(&trust.published);
        drop(trust);
        Self { state, published }
    }

    /// The roots in force now. It asks nothing of the network and does not wait for a check. They
    /// may have expired: who takes metadata with them judges it.
    #[must_use]
    pub fn in_force(&self) -> Arc<VerifiedRoots> {
        self.published.current()
    }

    /// The newest roots, asked for now. It blocks: call it from a blocking task. They may have
    /// expired: who takes metadata with them judges it.
    ///
    /// # Errors
    ///
    /// [`NewestRootsError`] when it is not known which roots are the newest.
    ///
    /// # Panics
    ///
    /// When it is called from an async task. Until the app starts again, the checks for updates and
    /// the requests for the newest roots then fail.
    pub fn newest(&self) -> Result<Arc<VerifiedRoots>, NewestRootsError> {
        let source = ReqwestReleaseSource::new(self.state.location.clone())
            .map_err(|_| NewestRootsError::Unavailable)?;
        newest_roots(&self.state, &source, ALGORITHMS)
    }
}

/// The newest roots that `source` publishes, walked from those in force of `state` and verified
/// with `algorithms`.
///
/// # Errors
///
/// [`NewestRootsError`] when it is not known which roots are the newest.
fn newest_roots(
    state: &GlueState,
    source: &dyn ReleaseSource,
    algorithms: &[&dyn SignatureAlgorithm],
) -> Result<Arc<VerifiedRoots>, NewestRootsError> {
    let mut trust = state
        .trust
        .lock()
        .map_err(|_| NewestRootsError::TrustUnavailable)?;
    match walk_keeping(&mut trust, source, &state.files.chain, algorithms) {
        WalkEnd::NothingNewer => Ok(trust.published.current()),
        WalkEnd::Refused(refusal) => Err(NewestRootsError::NextRootRefused(refusal)),
        WalkEnd::StepsSpent | WalkEnd::NotFetched => Err(NewestRootsError::Unavailable),
    }
}
