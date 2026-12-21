// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::collections::BTreeSet;

use super::{ApiHost, ModuleId, RootKind};

/// Whether a pack version needs the user's acceptance before install.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Acceptance {
    /// The user must accept this pack version.
    Required,
    /// No new acceptance is needed.
    NotRequired,
}

/// The review status of a pack version, decided from its trust root.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Review {
    /// Trusted through the primary root: reviewed by Nolishido.
    Reviewed,
    /// Trusted through a third-party root: not reviewed by Nolishido.
    NotReviewed {
        /// Whether the user must accept this version.
        acceptance: Acceptance,
    },
}

/// The user's accepted record for a pack: the API hosts and required modules last accepted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcceptedPack {
    api_hosts: BTreeSet<ApiHost>,
    modules: BTreeSet<ModuleId>,
}

impl AcceptedPack {
    /// The accepted record the caller passes in.
    #[must_use]
    pub fn new(api_hosts: BTreeSet<ApiHost>, modules: BTreeSet<ModuleId>) -> Self {
        Self { api_hosts, modules }
    }

    /// Whether the record already holds every API host and required module of a version, so the
    /// version adds none of them.
    fn covers(&self, api_hosts: &BTreeSet<ApiHost>, modules: &BTreeSet<ModuleId>) -> bool {
        api_hosts.is_subset(&self.api_hosts) && modules.is_subset(&self.modules)
    }
}

/// Decides the review status of a pack version from the kind of its trust root, the user's
/// accepted record and the version's API hosts and required modules.
///
/// A pack of the primary root is [`Review::Reviewed`]. A pack of a third-party root is
/// [`Review::NotReviewed`]: its acceptance is [`Acceptance::Required`] when there is no accepted
/// record or the version adds an API host or a required module to it, else
/// [`Acceptance::NotRequired`]. A version that only removes hosts or modules adds none.
#[must_use]
pub fn review(
    kind: RootKind,
    accepted: Option<&AcceptedPack>,
    api_hosts: &BTreeSet<ApiHost>,
    modules: &BTreeSet<ModuleId>,
) -> Review {
    if kind == RootKind::Primary {
        return Review::Reviewed;
    }
    let covered = accepted.is_some_and(|record| record.covers(api_hosts, modules));
    let acceptance = if covered {
        Acceptance::NotRequired
    } else {
        Acceptance::Required
    };
    Review::NotReviewed { acceptance }
}
