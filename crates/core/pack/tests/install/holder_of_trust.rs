// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! A holder of trust: the documents presented to it, the state that a refused one must leave as it was,
//! and the floor that an accepted one must reach, computed here from the keys that each document names
//! and the versions that each key signed.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;

use nolishido_pack::{InstallMetadata, InstallPorts, InstallRequest, install};
use nolishido_trust::{
    AcquiredPublishersList, AcquiredRegistryIndex, AcquisitionContext, AwsLcSha256, KeyId,
    MetadataKind, MinimumVersions, ModuleId, PackId, PublisherId, Role, RoleKeys,
    SeenVersions as _, Timestamp, TrustError, TrustRootId, TrustRoots, VerifiedRoot, Version,
    VersionedItem, verify_publishers_list, verify_registry_index,
};

use crate::fake_clock::FakeClock;
use crate::recording_seen_versions::RecordingSeenVersions;
use crate::sample_pack::{SAMPLE_MODULE, SAMPLE_PACK_ID, SAMPLE_PUBLISHER_ID};
use crate::signed_envelope::with_fake_algorithms;
use crate::signing_key::SigningKey;
use crate::trusted_root::{METADATA_EXPIRES_AT, NolishidoRoles};

/// The update start time of every presentation: one second before the valid metadata expires.
pub const NOW: u64 = METADATA_EXPIRES_AT - 1;

/// The seeds of the `publishers` key and of the `registry` key of root version 1.
pub const PUBLISHERS: &[u8] = &[0x21];
pub const REGISTRY: &[u8] = &[0x31];

/// The roles of a primary root.
const ROLES: [Role; 6] = [
    Role::Root,
    Role::Publishers,
    Role::Registry,
    Role::Release,
    Role::Licence,
    Role::Timestamp,
];

/// What a document is, with the seeds of the keys that it makes the current ones when it is accepted. All
/// the keys of a role or of a publisher must sign.
#[derive(Debug, Clone, Copy)]
pub enum Kind {
    Root {
        publishers: &'static [u8],
        registry: &'static [u8],
    },
    PublishersList {
        pack_publisher: &'static [u8],
    },
    RegistryIndex,
    Pack,
}

impl Kind {
    /// What has a version for each key; a root has none, since a rotation is judged by the trusted root.
    fn versioned(self) -> Option<Versioned> {
        match self {
            Self::Root { .. } => None,
            Self::PublishersList { .. } => Some(Versioned::PublishersList),
            Self::RegistryIndex => Some(Versioned::RegistryIndex),
            Self::Pack => Some(Versioned::Pack),
        }
    }
}

/// What has a version for each key that signs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Versioned {
    PublishersList,
    RegistryIndex,
    Pack,
}

/// A signed document as an attacker or a publisher can present it; a valid one unless it breaks a
/// rule whatever was presented before it.
pub struct Document {
    pub name: &'static str,
    pub kind: Kind,
    pub version: Version,
    /// The seeds of the keys that signed it.
    pub signers: &'static [u8],
    pub envelope: String,
    pub breaks_a_rule: bool,
}

impl Document {
    /// This document, marked as one that breaks a rule.
    pub fn breaking_a_rule(self) -> Self {
        Self {
            breaks_a_rule: true,
            ..self
        }
    }
}

/// Everything the trusted root shows, and how many trust roots the holder lists.
#[derive(Clone, PartialEq, Eq, Hash)]
struct TrustedRoot {
    id: TrustRootId,
    version: Version,
    expires_at: Timestamp,
    registry_url: Option<String>,
    roles: [Option<RoleKeys>; ROLES.len()],
    listed_roots: usize,
}

impl TrustedRoot {
    fn of(trust_roots: &TrustRoots) -> Self {
        let root: &VerifiedRoot = trust_roots.primary().root();
        Self {
            id: root.id().clone(),
            version: root.version(),
            expires_at: root.expires_at(),
            registry_url: root.registry_url().map(|url| url.as_str().to_owned()),
            roles: ROLES.map(|role| root.role_keys(role).cloned()),
            listed_roots: trust_roots.roots().count(),
        }
    }
}

/// What a refused document must leave as it was: the trusted root and every version recorded, under
/// any key.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Trusted {
    root: TrustedRoot,
    seen: Vec<(String, Version)>,
}

impl Trusted {
    /// Each part of this that is another one in `after`, for a failure message; keys are too long
    /// to print, so only their role is named.
    pub fn changes_to(&self, after: &Self) -> Vec<String> {
        let (from, to) = (&self.root, &after.root);
        let roles = ROLES
            .iter()
            .zip(from.roles.iter().zip(&to.roles))
            .filter(|(_, (from, to))| from != to)
            .map(|(role, _)| format!("keys or threshold of the {role:?} role"));
        [
            change("root id", &from.id, &to.id),
            change("root version", &from.version, &to.version),
            change("root expiry", &from.expires_at, &to.expires_at),
            change("registry location", &from.registry_url, &to.registry_url),
            change("trust roots listed", &from.listed_roots, &to.listed_roots),
            change("versions seen", &self.seen, &after.seen),
        ]
        .into_iter()
        .flatten()
        .chain(roles)
        .collect()
    }
}

/// `part` with its values `from` and `to`, or `None` when they are equal.
fn change<T: Debug + PartialEq>(part: &str, from: &T, to: &T) -> Option<String> {
    (from != to).then(|| format!("{part} from {from:?} to {to:?}"))
}

/// The highest version accepted of each kind signed by each key, by its seed.
type AcceptedVersions = BTreeMap<(Versioned, u8), Version>;

/// Everything the answer to the next document depends on. `accepted` is counted apart from the
/// versions the holder reports as seen, so an acceptance it failed to record still counts.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct State {
    pub trusted: Trusted,
    accepted: AcceptedVersions,
    held_list: Option<usize>,
    held_index: Option<usize>,
}

/// The seeds of the keys that sign each kind now: those of the last root and of the last publishers list
/// accepted. No publisher has keys before a list is held.
struct CurrentKeys {
    publishers: &'static [u8],
    registry: &'static [u8],
    pack_publisher: &'static [u8],
}

impl CurrentKeys {
    fn of(&self, versioned: Versioned) -> &'static [u8] {
        match versioned {
            Versioned::PublishersList => self.publishers,
            Versioned::RegistryIndex => self.registry,
            Versioned::Pack => self.pack_publisher,
        }
    }

    /// Takes the keys that an accepted document of `kind` names.
    fn take_from(&mut self, kind: Kind) {
        match kind {
            Kind::Root {
                publishers,
                registry,
            } => (self.publishers, self.registry) = (publishers, registry),
            Kind::PublishersList { pack_publisher } => self.pack_publisher = pack_publisher,
            Kind::RegistryIndex | Kind::Pack => {}
        }
    }
}

/// A holder of trust: its clock, the trust roots, the versions seen, and the last publishers list
/// and registry index it accepted, each with the number of its document.
pub struct Holder {
    clock: FakeClock,
    root: TrustRootId,
    trust_roots: TrustRoots,
    seen: RecordingSeenVersions,
    list: Option<(usize, AcquiredPublishersList)>,
    index: Option<(usize, AcquiredRegistryIndex)>,
    accepted: AcceptedVersions,
    current: CurrentKeys,
}

impl Holder {
    /// A holder trusting root version 1, whose trust root id is `root`, with no version seen and nothing
    /// acquired.
    pub fn new(root: &TrustRootId) -> Result<Self, TrustError> {
        Ok(Self {
            clock: FakeClock::at(NOW),
            root: root.clone(),
            trust_roots: NolishidoRoles::seeded().trust_roots()?,
            seen: RecordingSeenVersions::default(),
            list: None,
            index: None,
            accepted: AcceptedVersions::new(),
            current: CurrentKeys {
                publishers: PUBLISHERS,
                registry: REGISTRY,
                pack_publisher: &[],
            },
        })
    }

    /// A new holder after the documents numbered `order` were presented to it.
    pub fn after(
        root: &TrustRootId,
        documents: &[Document],
        order: &[usize],
    ) -> Result<Self, TrustError> {
        let mut holder = Self::new(root)?;
        for &number in order {
            holder.present(number, &documents[number]);
        }
        Ok(holder)
    }

    /// Presents `document` and answers whether it was accepted, or `None` when it cannot be
    /// presented: a registry index needs an acquired publishers list, and a pack needs both.
    pub fn present(&mut self, number: usize, document: &Document) -> Option<bool> {
        let envelope = document.envelope.as_bytes();
        let accepted = match document.kind {
            Kind::Root { .. } => self.present_root(envelope),
            Kind::PublishersList { .. } => self.present_list(number, envelope),
            Kind::RegistryIndex => self.present_index(number, envelope)?,
            Kind::Pack => self.present_pack(envelope)?,
        };
        if accepted {
            self.count(document);
        }
        Some(accepted)
    }

    /// Counts the version of the accepted `document` for each key that signed it, and takes the keys
    /// that it names.
    fn count(&mut self, document: &Document) {
        self.current.take_from(document.kind);
        let Some(versioned) = document.kind.versioned() else {
            return;
        };
        for &signer in document.signers {
            let highest = self
                .accepted
                .entry((versioned, signer))
                .or_insert(document.version);
            *highest = (*highest).max(document.version);
        }
    }

    fn present_root(&mut self, envelope: &[u8]) -> bool {
        let primary = self.trust_roots.primary().root().id().clone();
        with_fake_algorithms(|algorithms| {
            self.trust_roots
                .rotate(&primary, envelope, algorithms, &AwsLcSha256)
                .is_ok()
        })
    }

    fn present_list(&mut self, number: usize, envelope: &[u8]) -> bool {
        let root = self.trust_roots.primary().root();
        let acquired = with_fake_algorithms(|algorithms| {
            verify_publishers_list(envelope, root, algorithms, &AwsLcSha256)
        })
        .and_then(|list| list.acquire(root, &self.acquisition()));
        let Ok(list) = acquired else {
            return false;
        };
        self.list = Some((number, list));
        true
    }

    fn present_index(&mut self, number: usize, envelope: &[u8]) -> Option<bool> {
        let (_, list) = self.list.as_ref()?;
        let root = self.trust_roots.primary().root();
        let acquired = with_fake_algorithms(|algorithms| {
            verify_registry_index(envelope, root, list, algorithms, &AwsLcSha256)
        })
        .and_then(|index| index.acquire(root, &self.acquisition()));
        let Ok(index) = acquired else {
            return Some(false);
        };
        self.index = Some((number, index));
        Some(true)
    }

    /// Installs the pack of `envelope`, with the sample publisher recorded once a pack was accepted.
    fn present_pack(&self, envelope: &[u8]) -> Option<bool> {
        let (_, list) = self.list.as_ref()?;
        let (_, index) = self.index.as_ref()?;
        let built_in_modules = BTreeSet::from([ModuleId::new(SAMPLE_MODULE.to_owned())]);
        let publisher = PublisherId::new(SAMPLE_PUBLISHER_ID.to_owned());
        let a_pack_was_accepted = self
            .accepted
            .keys()
            .any(|(versioned, _)| *versioned == Versioned::Pack);
        let recorded = a_pack_was_accepted.then_some(&publisher);
        let request = InstallRequest::new(
            sample_pack_id(),
            envelope,
            &built_in_modules,
            None,
            recorded,
        );
        let metadata = InstallMetadata::new(&self.trust_roots, list, index);
        let installed = with_fake_algorithms(|algorithms| {
            let ports = InstallPorts::new(algorithms, &AwsLcSha256, &self.seen);
            install(&request, &metadata, &ports)
        });
        Some(installed.is_ok())
    }

    /// The acquisition of one update that starts at the common start time, in a build that embeds
    /// version 1 as the minimum of both metadata kinds: no document is below it, so only the
    /// versions seen refuse one.
    fn acquisition(&self) -> AcquisitionContext<'_> {
        let minimum = Some(Version::new(1));
        AcquisitionContext::new(
            &self.clock,
            &self.seen,
            MinimumVersions::new(minimum, minimum),
        )
    }

    /// The highest version of `kind` that all its current keys have reached; `None` when there is
    /// none.
    pub fn floor(&self, kind: Kind) -> Result<Option<Version>, TrustError> {
        let Some(versioned) = kind.versioned() else {
            return Ok(None);
        };
        let reached = self
            .current
            .of(versioned)
            .iter()
            .map(|&signer| self.reached(versioned, signer))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(reached.into_iter().min().flatten())
    }

    /// Whether a key that is no longer a current one signed a higher version of the kind of `document`
    /// than its own.
    pub fn is_below_a_replaced_key(&self, document: &Document) -> bool {
        document.kind.versioned().is_some_and(|versioned| {
            let current = self.current.of(versioned);
            self.accepted.iter().any(|((signed, signer), version)| {
                *signed == versioned && !current.contains(signer) && *version > document.version
            })
        })
    }

    /// The highest version of `versioned` signed by the key of the seed `signer`, seen or accepted.
    fn reached(&self, versioned: Versioned, signer: u8) -> Result<Option<Version>, TrustError> {
        let seen = self.seen.highest(&self.item(versioned, signer))?;
        Ok(seen.max(self.accepted.get(&(versioned, signer)).copied()))
    }

    /// The item under which the versions of `versioned` signed by the key of the seed `signer` are
    /// recorded.
    fn item(&self, versioned: Versioned, signer: u8) -> VersionedItem {
        let root = self.root.clone();
        let key = KeyId::new(SigningKey::new(signer).declared_id().to_owned());
        let metadata = |root, key, kind| VersionedItem::Metadata { root, kind, key };
        match versioned {
            Versioned::PublishersList => metadata(root, key, MetadataKind::PublishersList),
            Versioned::RegistryIndex => metadata(root, key, MetadataKind::RegistryIndex),
            Versioned::Pack => VersionedItem::SignedPack {
                root,
                pack: sample_pack_id(),
                key,
            },
        }
    }

    /// The state of this holder.
    pub fn state(&self) -> State {
        State {
            trusted: Trusted {
                root: TrustedRoot::of(&self.trust_roots),
                seen: self.seen.content(),
            },
            accepted: self.accepted.clone(),
            held_list: self.list.as_ref().map(|(number, _)| *number),
            held_index: self.index.as_ref().map(|(number, _)| *number),
        }
    }
}

fn sample_pack_id() -> PackId {
    PackId::new(SAMPLE_PACK_ID.to_owned())
}
