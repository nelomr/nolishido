// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Requirement "Refused documents change nothing": a fixed set of root rotations, publishers lists,
//! registry indexes and packs, some valid and each other one breaking one rule, presented in every
//! order and any number of times to one holder of trust, all at one update start time.
//!
//! The orders are walked breadth first over the states they reach: every document is presented in
//! every state, and a state not met before is walked in turn, so the walk ends with every order
//! covered and a violation is reported with a shortest order that leads to it. A state is reached
//! again by presenting its documents to a new holder. The state holds everything the trusted root
//! shows, its keys included, because they decide who signs the next document.

use std::collections::{BTreeSet, HashSet, VecDeque};
use std::fmt::Debug;

use nolishido_pack::{InstallMetadata, InstallPorts, InstallRequest, install};
use nolishido_trust::{
    AcquiredPublishersList, AcquiredRegistryIndex, AcquisitionContext, AwsLcSha256,
    InMemorySeenVersions, MetadataKind, MinimumVersions, ModuleId, PackId, PublisherId, Role,
    RoleKeys, SeenVersions as _, Timestamp, TrustError, TrustRootId, TrustRoots, VerifiedRoot,
    Version, VersionedItem, verify_publishers_list, verify_registry_index,
};
use serde_json::{Value, json};

use crate::acquired_chain::nolishido_root_id;
use crate::edited_sample_pack::signed_sample_pack_with;
use crate::fake_clock::FakeClock;
use crate::publishers_list_payload::publishers_list_text;
use crate::registry_index_payload::{ListedPack, registry_index_text};
use crate::sample_pack::{SAMPLE_MODULE, SAMPLE_PACK_ID, SAMPLE_PUBLISHER_ID};
use crate::signed_envelope::{
    PUBLISHERS_LIST_PAYLOAD_TYPE, REGISTRY_INDEX_PAYLOAD_TYPE, ROOT_PAYLOAD_TYPE, signed_text_by,
    with_fake_algorithms,
};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_ONE, THRESHOLD_TWO};
use crate::trusted_root::{METADATA_EXPIRES_AT, NolishidoRoles};

/// The update start time of every presentation: one second before the valid metadata expires.
const NOW: u64 = METADATA_EXPIRES_AT - 1;

/// The expiry of the root metadata every rotation must refuse, one second after that of the valid
/// roots, so a holder that takes it from a refused root shows it.
const REFUSED_ROOT_EXPIRES_AT: u64 = METADATA_EXPIRES_AT + 1;

/// The seeds of the `root` key of root metadata versions 1, 2 and 3.
const ROOT_KEY_1: u8 = 0x11;
const ROOT_KEY_2: u8 = 0x12;
const ROOT_KEY_3: u8 = 0x13;

/// The roles of a primary root.
const ROLES: [Role; 6] = [
    Role::Root,
    Role::Publishers,
    Role::Registry,
    Role::Release,
    Role::Licence,
    Role::Timestamp,
];

#[derive(Debug, Clone, Copy)]
enum Kind {
    Root,
    PublishersList,
    RegistryIndex,
    Pack,
}

/// A signed document as an attacker or a publisher can present it; a valid one unless it breaks a
/// rule whatever was presented before it.
struct Document {
    name: &'static str,
    kind: Kind,
    version: Version,
    envelope: String,
    breaks_a_rule: bool,
}

impl Document {
    fn new(name: &'static str, kind: Kind, version: u64, envelope: String) -> Self {
        Self {
            name,
            kind,
            version: Version::new(version),
            envelope,
            breaks_a_rule: false,
        }
    }

    /// This document, marked as one that breaks a rule.
    fn breaking_a_rule(self) -> Self {
        Self {
            breaks_a_rule: true,
            ..self
        }
    }
}

/// Root metadata `version` expiring at `expires_at`: the Nolishido root with the key of
/// `root_key` as its only `root` key.
fn root_metadata(version: u64, root_key: u8, expires_at: u64) -> Value {
    let mut metadata = NolishidoRoles::seeded().payload();
    metadata["version"] = json!(version);
    metadata["expires_at"] = json!(expires_at);
    metadata["roles"]["root"] =
        Value::Object(SigningKeySet::new(&[root_key], THRESHOLD_ONE).listed());
    metadata
}

/// Root metadata `version` that a rotation must refuse, with other keys than the trusted root's in
/// its five delegated roles, so a holder that takes them from a refused root shows it.
fn refused_root_metadata(version: u64, root_key: u8) -> Value {
    let mut metadata = root_metadata(version, root_key, REFUSED_ROOT_EXPIRES_AT);
    for (role, seed) in [
        ("publishers", 0x22),
        ("registry", 0x32),
        ("release", 0x42),
        ("licence", 0x52),
        ("timestamp", 0x57),
    ] {
        metadata["roles"][role] =
            Value::Object(SigningKeySet::new(&[seed], THRESHOLD_ONE).listed());
    }
    metadata
}

/// `metadata` with a registry location, which a primary root never carries.
fn with_registry_location(mut metadata: Value) -> Value {
    metadata["registry_url"] = json!("https://registry.example.org/");
    metadata
}

/// `metadata` without its `licence` role.
fn without_licence_role(mut metadata: Value) -> Value {
    if let Some(roles) = metadata["roles"].as_object_mut() {
        roles.remove("licence");
    }
    metadata
}

/// Two valid rotations, the second to an expired root, which a rotation accepts and the
/// acquisition of any metadata refuses; and rotations not signed by the trusted root, not
/// delegating every role, not to the next version and carrying a registry location. The last keeps
/// the trusted delegated keys, so that location is all it has wrong.
fn root_rotations() -> Vec<Document> {
    let keys_1_and_2 = SigningKeySet::new(&[ROOT_KEY_1, ROOT_KEY_2], THRESHOLD_TWO);
    let keys_2_and_3 = SigningKeySet::new(&[ROOT_KEY_2, ROOT_KEY_3], THRESHOLD_TWO);
    let key_2 = SigningKeySet::new(&[ROOT_KEY_2], THRESHOLD_ONE);
    let root_2 = root_metadata(2, ROOT_KEY_2, METADATA_EXPIRES_AT);
    let refused_root_2 = refused_root_metadata(2, ROOT_KEY_2);
    let rotation = |name, version, signer: &SigningKeySet, metadata: &Value| {
        let envelope = signed_text_by(signer, ROOT_PAYLOAD_TYPE, &metadata.to_string());
        Document::new(name, Kind::Root, version, envelope)
    };
    vec![
        rotation("root 2", 2, &keys_1_and_2, &root_2),
        rotation(
            "root 2 signed only by its own key",
            2,
            &key_2,
            &refused_root_2,
        )
        .breaking_a_rule(),
        rotation(
            "root 2 without the licence role",
            2,
            &keys_1_and_2,
            &without_licence_role(refused_root_2.clone()),
        )
        .breaking_a_rule(),
        rotation(
            "root 1 signed again",
            1,
            &keys_1_and_2,
            &refused_root_metadata(1, ROOT_KEY_1),
        )
        .breaking_a_rule(),
        rotation(
            "root 2 with a registry location",
            2,
            &keys_1_and_2,
            &with_registry_location(root_metadata(2, ROOT_KEY_2, REFUSED_ROOT_EXPIRES_AT)),
        )
        .breaking_a_rule(),
        rotation(
            "root 3, expired",
            3,
            &keys_2_and_3,
            &root_metadata(3, ROOT_KEY_3, NOW),
        ),
    ]
}

/// The text of the publishers list `version` expiring at `expires_at`.
fn list_text(version: u64, expires_at: u64) -> Result<String, serde_json::Error> {
    let mut list: Value = serde_json::from_str(&publishers_list_text())?;
    list["version"] = json!(version);
    list["expires_at"] = json!(expires_at);
    Ok(list.to_string())
}

/// `envelope` whose signatures all claim the only key of `claimed`, whoever made them.
fn claiming_the_key_of(
    claimed: &SigningKeySet,
    envelope: &str,
) -> Result<String, serde_json::Error> {
    let mut envelope: Value = serde_json::from_str(envelope)?;
    for entry in envelope["signatures"].as_array_mut().into_iter().flatten() {
        entry["keyid"] = claimed.listed()["keys"][0]["keyid"].clone();
    }
    Ok(envelope.to_string())
}

/// Publishers lists 1 and 2, valid, and two of version 3, one expired and one forged: signed by the
/// `registry` key under the key id of the `publishers` key, so only the signature itself is wrong.
fn publishers_lists() -> Result<Vec<Document>, serde_json::Error> {
    let NolishidoRoles {
        publishers,
        registry,
        ..
    } = NolishidoRoles::seeded();
    let signed = |signer, version, expires_at| {
        let text = list_text(version, expires_at)?;
        Ok(signed_text_by(signer, PUBLISHERS_LIST_PAYLOAD_TYPE, &text))
    };
    let list =
        |name, version, envelope| Document::new(name, Kind::PublishersList, version, envelope);
    let by_registry = signed(&registry, 3, METADATA_EXPIRES_AT)?;
    let forged = claiming_the_key_of(&publishers, &by_registry)?;
    Ok(vec![
        list("list 1", 1, signed(&publishers, 1, METADATA_EXPIRES_AT)?),
        list("list 2", 2, signed(&publishers, 2, METADATA_EXPIRES_AT)?),
        list("list 3, expired", 3, signed(&publishers, 3, NOW)?).breaking_a_rule(),
        list("list 3 forged by the registry", 3, forged).breaking_a_rule(),
    ])
}

/// The text of the registry index `version` expiring at `expires_at`, pinning the valid
/// publishers list `list_version` and listing `pack`.
fn index_text(
    version: u64,
    expires_at: u64,
    list_version: u64,
    pack: &Document,
) -> Result<String, serde_json::Error> {
    let listed = ListedPack {
        id: SAMPLE_PACK_ID,
        version: pack.version.get(),
        envelope: &pack.envelope,
    };
    let list = list_text(list_version, METADATA_EXPIRES_AT)?;
    let mut index: Value = serde_json::from_str(&registry_index_text(&list, &listed))?;
    index["version"] = json!(version);
    index["expires_at"] = json!(expires_at);
    index["publishers_list"]["version"] = json!(list_version);
    Ok(index.to_string())
}

/// Registry indexes 1, 2 and 3, valid, each listing another of the three packs so that every pack
/// can reach its own checks, an expired one and one signed by the `publishers` keys.
fn registry_indexes(packs: &[Document; 3]) -> Result<Vec<Document>, serde_json::Error> {
    let roles = NolishidoRoles::seeded();
    let [pack_1, pack_2, pack_3] = packs;
    let index = |name, version, signer: &SigningKeySet, text: String| {
        let envelope = signed_text_by(signer, REGISTRY_INDEX_PAYLOAD_TYPE, &text);
        Document::new(name, Kind::RegistryIndex, version, envelope)
    };
    let registry = &roles.registry;
    Ok(vec![
        index(
            "index 1 of list 1 and pack 2",
            1,
            registry,
            index_text(1, METADATA_EXPIRES_AT, 1, pack_2)?,
        ),
        index(
            "index 2 of list 1 and pack 1",
            2,
            registry,
            index_text(2, METADATA_EXPIRES_AT, 1, pack_1)?,
        ),
        index(
            "index 3 of list 2 and pack 3",
            3,
            registry,
            index_text(3, METADATA_EXPIRES_AT, 2, pack_3)?,
        ),
        index(
            "index 4, expired",
            4,
            registry,
            index_text(4, NOW, 1, pack_1)?,
        )
        .breaking_a_rule(),
        index(
            "index 5 signed by the publishers keys",
            5,
            &roles.publishers,
            index_text(5, METADATA_EXPIRES_AT, 1, pack_1)?,
        )
        .breaking_a_rule(),
    ])
}

/// The sample pack `version` requiring `module`, signed by the sample publisher.
fn sample_pack(
    name: &'static str,
    version: u64,
    module: &str,
) -> Result<Document, serde_json::Error> {
    let envelope = signed_sample_pack_with(|manifest| {
        manifest.insert("version".to_owned(), json!(version));
        manifest.insert("required_modules".to_owned(), json!([module]));
    })?;
    Ok(Document::new(name, Kind::Pack, version, envelope))
}

/// Every document presented.
fn documents() -> Result<Vec<Document>, serde_json::Error> {
    let packs = [
        sample_pack("pack 1", 1, SAMPLE_MODULE)?,
        sample_pack("pack 2", 2, SAMPLE_MODULE)?,
        sample_pack("pack 3 of a module not built in", 3, "missing-module")?.breaking_a_rule(),
    ];
    let mut documents = root_rotations();
    documents.extend(publishers_lists()?);
    documents.extend(registry_indexes(&packs)?);
    documents.extend(packs);
    Ok(documents)
}

/// The highest version of each kind that has one.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
struct HighestVersions {
    publishers_list: Option<Version>,
    registry_index: Option<Version>,
    pack: Option<Version>,
}

impl HighestVersions {
    /// The highest version of `kind`; a root has none, since a rotation is judged by the trusted
    /// root.
    fn of(&self, kind: Kind) -> Option<Version> {
        match kind {
            Kind::Root => None,
            Kind::PublishersList => self.publishers_list,
            Kind::RegistryIndex => self.registry_index,
            Kind::Pack => self.pack,
        }
    }

    /// Raises the highest version of `document`'s kind to its version.
    fn raise_to(&mut self, document: &Document) {
        let highest = match document.kind {
            Kind::Root => return,
            Kind::PublishersList => &mut self.publishers_list,
            Kind::RegistryIndex => &mut self.registry_index,
            Kind::Pack => &mut self.pack,
        };
        *highest = (*highest).max(Some(document.version));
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

/// What a refused document must leave as it was: the trusted root and every highest version seen.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Trusted {
    root: TrustedRoot,
    seen: HighestVersions,
}

impl Trusted {
    /// Each part of this that is another one in `after`, for a failure message; keys are too long
    /// to print, so only their role is named.
    fn changes_to(&self, after: &Self) -> Vec<String> {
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

/// Everything the answer to the next document depends on. `accepted` is counted apart from the
/// versions the holder reports as seen, so an acceptance it failed to record still counts.
#[derive(Clone, PartialEq, Eq, Hash)]
struct State {
    trusted: Trusted,
    accepted: HighestVersions,
    held_list: Option<usize>,
    held_index: Option<usize>,
}

/// A holder of trust: its clock, the trust roots, the versions seen, and the last publishers list
/// and registry index it accepted, each with the number of its document.
struct Holder {
    clock: FakeClock,
    trust_roots: TrustRoots,
    seen: InMemorySeenVersions,
    list: Option<(usize, AcquiredPublishersList)>,
    index: Option<(usize, AcquiredRegistryIndex)>,
    accepted: HighestVersions,
}

impl Holder {
    /// A holder trusting root version 1, with no version seen and nothing acquired.
    fn new() -> Result<Self, TrustError> {
        Ok(Self {
            clock: FakeClock::at(NOW),
            trust_roots: NolishidoRoles::seeded().trust_roots()?,
            seen: InMemorySeenVersions::default(),
            list: None,
            index: None,
            accepted: HighestVersions::default(),
        })
    }

    /// A new holder after the documents numbered `order` were presented to it.
    fn after(documents: &[Document], order: &[usize]) -> Result<Self, TrustError> {
        let mut holder = Self::new()?;
        for &number in order {
            holder.present(number, &documents[number]);
        }
        Ok(holder)
    }

    /// Presents `document` and answers whether it was accepted, or `None` when it cannot be
    /// presented: a registry index needs an acquired publishers list, and a pack needs both.
    fn present(&mut self, number: usize, document: &Document) -> Option<bool> {
        let envelope = document.envelope.as_bytes();
        let accepted = match document.kind {
            Kind::Root => self.present_root(envelope),
            Kind::PublishersList => self.present_list(number, envelope),
            Kind::RegistryIndex => self.present_index(number, envelope)?,
            Kind::Pack => self.present_pack(envelope)?,
        };
        if accepted {
            self.accepted.raise_to(document);
        }
        Some(accepted)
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
        let pack = PackId::new(SAMPLE_PACK_ID.to_owned());
        let publisher = PublisherId::new(SAMPLE_PUBLISHER_ID.to_owned());
        let recorded = self.accepted.pack.is_some().then_some(&publisher);
        let request = InstallRequest::new(pack, envelope, &built_in_modules, None, recorded);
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

    /// The state of this holder, whose versions seen are those of the trust root `root`.
    fn state(&self, root: &TrustRootId) -> Result<State, TrustError> {
        let metadata = |kind| VersionedItem::Metadata {
            root: root.clone(),
            kind,
        };
        let pack = VersionedItem::Pack {
            root: root.clone(),
            pack: PackId::new(SAMPLE_PACK_ID.to_owned()),
        };
        let seen = HighestVersions {
            publishers_list: self.seen.highest(&metadata(MetadataKind::PublishersList))?,
            registry_index: self.seen.highest(&metadata(MetadataKind::RegistryIndex))?,
            pack: self.seen.highest(&pack)?,
        };
        Ok(State {
            trusted: Trusted {
                root: TrustedRoot::of(&self.trust_roots),
                seen,
            },
            accepted: self.accepted,
            held_list: self.list.as_ref().map(|(number, _)| *number),
            held_index: self.index.as_ref().map(|(number, _)| *number),
        })
    }
}

/// One document presented after an order of others.
struct Presentation<'a> {
    document: &'a Document,
    accepted: bool,
    before: State,
    after: State,
}

impl Presentation<'_> {
    /// What is wrong with this presentation, or `None`: a refused document must leave what is
    /// trusted as it was, and an accepted one must be valid and not below the highest version of
    /// its kind, neither the one seen nor the one accepted before.
    fn violation(&self) -> Option<String> {
        if self.accepted && self.document.breaks_a_rule {
            Some("was accepted though it breaks a rule".to_owned())
        } else if self.accepted {
            let version = self.document.version;
            self.highest_before()
                .filter(|&highest| version < highest)
                .map(|highest| format!("was accepted at {version:?}, below {highest:?}"))
        } else {
            let (before, after) = (&self.before.trusted, &self.after.trusted);
            (before != after)
                .then(|| format!("was refused and changed {:?}", before.changes_to(after)))
        }
    }

    /// The highest version of the document's kind before it, seen or accepted.
    fn highest_before(&self) -> Option<Version> {
        let kind = self.document.kind;
        let seen = self.before.trusted.seen.of(kind);
        seen.max(self.before.accepted.of(kind))
    }
}

/// Presents the document numbered `number` to a new holder after `order`; `None` when it cannot be
/// presented there.
fn presented_after<'a>(
    documents: &'a [Document],
    order: &[usize],
    number: usize,
    root: &TrustRootId,
) -> Result<Option<Presentation<'a>>, TrustError> {
    let document = &documents[number];
    let mut holder = Holder::after(documents, order)?;
    let before = holder.state(root)?;
    let Some(accepted) = holder.present(number, document) else {
        return Ok(None);
    };
    Ok(Some(Presentation {
        document,
        accepted,
        before,
        after: holder.state(root)?,
    }))
}

/// What the walk over every order found.
#[derive(Default)]
struct Walk {
    /// The numbers of the documents accepted in at least one order.
    accepted: HashSet<usize>,
    /// The first presentation with something wrong, after a shortest order that leads to it.
    violation: Option<String>,
}

/// Presents every one of `documents` in every state they reach, up to the first presentation with
/// something wrong.
fn walk(documents: &[Document]) -> Result<Walk, TrustError> {
    let root = nolishido_root_id()?;
    let mut walk = Walk::default();
    let mut reached = HashSet::from([Holder::new()?.state(&root)?]);
    let mut orders = VecDeque::from([Vec::new()]);
    while let Some(order) = orders.pop_front() {
        for number in 0..documents.len() {
            let Some(presentation) = presented_after(documents, &order, number, &root)? else {
                continue;
            };
            if let Some(violation) = presentation.violation() {
                let earlier: Vec<&str> =
                    order.iter().map(|&number| documents[number].name).collect();
                let name = presentation.document.name;
                walk.violation = Some(format!("after {earlier:?}, {name:?} {violation}"));
                return Ok(walk);
            }
            if presentation.accepted {
                walk.accepted.insert(number);
            }
            if reached.insert(presentation.after) {
                orders.push_back([order.as_slice(), &[number]].concat());
            }
        }
    }
    Ok(walk)
}

/// The names of the valid `documents` that are not in `accepted`.
fn valid_but_never_accepted(
    documents: &[Document],
    accepted: &HashSet<usize>,
) -> Vec<&'static str> {
    documents
        .iter()
        .enumerate()
        .filter(|(number, document)| !document.breaks_a_rule && !accepted.contains(number))
        .map(|(_, document)| document.name)
        .collect()
}

#[test]
fn refused_document_leaves_no_trace_in_any_order() {
    let documents = documents().expect("the fixture documents are JSON objects");

    let walk =
        walk(&documents).expect("root version 1 is trusted and the versions seen are readable");

    assert!(
        walk.violation.is_none(),
        "a refused document left a trace, or an invalid or older one was accepted: {:?}",
        walk.violation
    );
    let never_accepted = valid_but_never_accepted(&documents, &walk.accepted);
    assert!(
        never_accepted.is_empty(),
        "valid documents accepted in no order: {never_accepted:?}"
    );
}
