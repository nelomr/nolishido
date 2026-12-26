// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

#[cfg(feature = "third-party-roots")]
use super::require_role_in_scope;
use super::{Role, TrustError, TrustRootId, VerifiedRoot};

/// The roles the primary root delegates, in the order a missing one is reported.
const PRIMARY_ROLES: [Role; 6] = [
    Role::Root,
    Role::Publishers,
    Role::Registry,
    Role::Release,
    Role::Licence,
    Role::Timestamp,
];

/// The kind of a trust root in the list of trust roots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RootKind {
    /// The primary root: the only trust root used for `release` and `licence`.
    Primary,
    /// A third-party root, available only with the `third-party-roots` feature.
    #[cfg(feature = "third-party-roots")]
    ThirdParty,
}

/// A verified root with its kind in the list of trust roots.
#[derive(Debug, Clone)]
pub struct TrustRoot {
    root: VerifiedRoot,
    kind: RootKind,
}

impl TrustRoot {
    /// The verified root metadata of this trust root.
    #[must_use]
    pub fn root(&self) -> &VerifiedRoot {
        &self.root
    }

    /// The kind of this trust root.
    #[must_use]
    pub fn kind(&self) -> RootKind {
        self.kind
    }

    /// Replaces the verified root metadata of this trust root with `root`, keeping its kind.
    pub(crate) fn replace_root(&mut self, root: VerifiedRoot) {
        self.root = root;
    }
}

/// The list of trust roots the verifier trusts, the primary root first.
#[cfg_attr(
    not(feature = "third-party-roots"),
    doc = r"
Without the `third-party-roots` feature the list offers no way to add a trust root:
`TrustRoots::import` does not exist, so this does not compile.

```compile_fail,E0599
use nolishido_trust::{Digest, SignatureAlgorithm, TrustRootId, TrustRoots};

fn add_a_trust_root(
    roots: &mut TrustRoots,
    envelope: &[u8],
    confirmed: &TrustRootId,
    algorithms: &[&dyn SignatureAlgorithm],
    digest: &dyn Digest,
) {
    let _added = TrustRoots::import(roots, envelope, confirmed, algorithms, digest);
}
```"
)]
#[cfg_attr(
    feature = "third-party-roots",
    doc = r"
With the `third-party-roots` feature the list adds a trust root through `TrustRoots::import`, so
this compiles.

```no_run
use nolishido_trust::{Digest, SignatureAlgorithm, TrustRootId, TrustRoots};

fn add_a_trust_root(
    roots: &mut TrustRoots,
    envelope: &[u8],
    confirmed: &TrustRootId,
    algorithms: &[&dyn SignatureAlgorithm],
    digest: &dyn Digest,
) {
    let _added = TrustRoots::import(roots, envelope, confirmed, algorithms, digest);
}
```"
)]
#[derive(Debug, Clone)]
pub struct TrustRoots {
    primary: TrustRoot,
    #[cfg(feature = "third-party-roots")]
    third_party: Vec<TrustRoot>,
}

impl TrustRoots {
    /// The list of trust roots holding `primary` as its primary root.
    ///
    /// # Errors
    ///
    /// [`TrustError::PrimaryRoleMissing`] when `primary` does not delegate one of the six roles,
    /// then [`TrustError::PrimaryRegistryUrl`] when `primary` carries a registry location.
    pub fn new(primary: VerifiedRoot) -> Result<TrustRoots, TrustError> {
        require_every_role(&primary)?;
        refuse_registry_url(&primary)?;
        Ok(Self {
            primary: TrustRoot {
                root: primary,
                kind: RootKind::Primary,
            },
            #[cfg(feature = "third-party-roots")]
            third_party: Vec::new(),
        })
    }

    /// Every trust root of the list, the primary root first, then the third-party roots in the
    /// order they were imported.
    pub fn roots(&self) -> impl Iterator<Item = &TrustRoot> {
        let roots = std::iter::once(&self.primary);
        #[cfg(feature = "third-party-roots")]
        let roots = roots.chain(self.third_party.iter());
        roots
    }

    /// The primary root.
    #[must_use]
    pub fn primary(&self) -> &TrustRoot {
        &self.primary
    }

    /// Adds `root` as a third-party root after the ones already imported and returns it as listed.
    #[cfg(feature = "third-party-roots")]
    pub(crate) fn add_third_party(&mut self, root: VerifiedRoot) -> &TrustRoot {
        self.third_party.push_mut(TrustRoot {
            root,
            kind: RootKind::ThirdParty,
        })
    }

    /// The listed trust root whose trust root id is `id`: the primary root, then the third-party
    /// roots.
    ///
    /// # Errors
    ///
    /// [`TrustError::TrustRootNotListed`] when no listed trust root has the id `id`.
    pub(crate) fn listed_mut(&mut self, id: &TrustRootId) -> Result<&mut TrustRoot, TrustError> {
        if self.primary.root.id() == id {
            return Ok(&mut self.primary);
        }
        #[cfg(feature = "third-party-roots")]
        if let Some(listed) = self
            .third_party
            .iter_mut()
            .find(|listed| listed.root.id() == id)
        {
            return Ok(listed);
        }
        Err(TrustError::TrustRootNotListed)
    }

    /// Whether no listed trust root, the primary root included, has the trust root id `id`.
    ///
    /// # Errors
    ///
    /// [`TrustError::TrustRootAlreadyListed`] when a listed trust root has the id `id`.
    #[cfg(feature = "third-party-roots")]
    pub(crate) fn require_unlisted(&self, id: &TrustRootId) -> Result<(), TrustError> {
        if self.roots().any(|listed| listed.root.id() == id) {
            Err(TrustError::TrustRootAlreadyListed)
        } else {
            Ok(())
        }
    }
}

/// Whether `root` follows the rules of a trust root of kind `kind`: the primary root delegates
/// every role and carries no registry location; a third-party root names only roles in its scope
/// and carries a registry location.
///
/// # Errors
///
/// For the primary root, [`TrustError::PrimaryRoleMissing`], then
/// [`TrustError::PrimaryRegistryUrl`]; for a third-party root, `TrustError::RoleOutOfScope`, then
/// `TrustError::RegistryUrlMissing`.
pub(crate) fn require_kind_rules(kind: RootKind, root: &VerifiedRoot) -> Result<(), TrustError> {
    match kind {
        RootKind::Primary => {
            require_every_role(root)?;
            refuse_registry_url(root)
        }
        #[cfg(feature = "third-party-roots")]
        RootKind::ThirdParty => {
            require_named_roles_in_scope(root)?;
            require_registry_url(root)
        }
    }
}

/// Whether `confirmed`, the fingerprint the user confirmed out of band, is the trust root id of
/// `root`.
///
/// # Errors
///
/// [`TrustError::FingerprintMismatch`] when `confirmed` is another trust root id.
#[cfg(feature = "third-party-roots")]
pub(crate) fn require_confirmed_fingerprint(
    root: &VerifiedRoot,
    confirmed: &TrustRootId,
) -> Result<(), TrustError> {
    if root.id() == confirmed {
        Ok(())
    } else {
        Err(TrustError::FingerprintMismatch)
    }
}

/// Whether every role that third-party `root` names is in the scope of a third-party root.
///
/// # Errors
///
/// [`TrustError::RoleOutOfScope`] with the first role, in [`PRIMARY_ROLES`] order, that `root`
/// names out of scope.
#[cfg(feature = "third-party-roots")]
pub(crate) fn require_named_roles_in_scope(root: &VerifiedRoot) -> Result<(), TrustError> {
    PRIMARY_ROLES
        .into_iter()
        .filter(|role| root.role_keys(*role).is_some())
        .try_for_each(|role| require_role_in_scope(RootKind::ThirdParty, role))
}

/// Whether third-party `root` carries its registry location: a third-party root has one.
///
/// # Errors
///
/// [`TrustError::RegistryUrlMissing`] when `root` carries no registry location.
#[cfg(feature = "third-party-roots")]
pub(crate) fn require_registry_url(root: &VerifiedRoot) -> Result<(), TrustError> {
    root.registry_url()
        .map_or(Err(TrustError::RegistryUrlMissing), |_| Ok(()))
}

/// Whether `primary` delegates every role of [`PRIMARY_ROLES`].
///
/// # Errors
///
/// [`TrustError::PrimaryRoleMissing`] with the first role, in [`PRIMARY_ROLES`] order, that
/// `primary` does not list.
fn require_every_role(primary: &VerifiedRoot) -> Result<(), TrustError> {
    PRIMARY_ROLES
        .into_iter()
        .find(|role| primary.role_keys(*role).is_none())
        .map_or(Ok(()), |role| Err(TrustError::PrimaryRoleMissing(role)))
}

/// Whether `primary` carries no registry location: the primary root has none.
///
/// # Errors
///
/// [`TrustError::PrimaryRegistryUrl`] when `primary` carries a registry location.
fn refuse_registry_url(primary: &VerifiedRoot) -> Result<(), TrustError> {
    primary
        .registry_url()
        .map_or(Ok(()), |_| Err(TrustError::PrimaryRegistryUrl))
}
