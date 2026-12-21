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
//! again by presenting its documents to a new holder.

use std::collections::{BTreeSet, HashSet, VecDeque};

use nolishido_pack::{InstallMetadata, InstallPorts, InstallRequest, install};
use nolishido_trust::{
    AcquiredPublishersList, AcquiredRegistryIndex, AcquisitionContext, AwsLcSha256,
    InMemorySeenVersions, MetadataKind, MinimumVersions, ModuleId, PackId, SeenVersions as _,
    TrustError, TrustRootId, TrustRoots, Version, VersionedItem, verify_publishers_list,
    verify_registry_index,
};
use serde_json::{Value, json};

use crate::acquired_chain::nolishido_root_id;
use crate::edited_sample_pack::signed_sample_pack_with;
use crate::fake_clock::FakeClock;
use crate::publishers_list_payload::publishers_list_text;
use crate::registry_index_payload::{ListedPack, registry_index_text};
use crate::sample_pack::{SAMPLE_MODULE, SAMPLE_PACK_ID};
use crate::signed_envelope::{
    PUBLISHERS_LIST_PAYLOAD_TYPE, REGISTRY_INDEX_PAYLOAD_TYPE, ROOT_PAYLOAD_TYPE, signed_text_by,
    with_fake_algorithms,
};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_ONE, THRESHOLD_TWO};
use crate::trusted_root::{METADATA_EXPIRES_AT, NolishidoRoles};

/// The update start time of every presentation: one second before the valid metadata expires.
const NOW: u64 = METADATA_EXPIRES_AT - 1;

/// The seeds of the `root` key of root metadata versions 1, 2 and 3.
const ROOT_KEY_1: u8 = 0x11;
const ROOT_KEY_2: u8 = 0x12;
const ROOT_KEY_3: u8 = 0x13;

#[derive(Debug, Clone, Copy)]
enum Kind {
    Root,
    PublishersList,
    RegistryIndex,
    Pack,
}

/// A signed document as an attacker or a publisher can present it.
struct Document {
    name: &'static str,
    kind: Kind,
    version: Version,
    envelope: String,
}

impl Document {
    fn new(name: &'static str, kind: Kind, version: u64, envelope: String) -> Self {
        Self {
            name,
            kind,
            version: Version::new(version),
            envelope,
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

/// `metadata` without its `licence` role.
fn without_licence_role(mut metadata: Value) -> Value {
    if let Some(roles) = metadata["roles"].as_object_mut() {
        roles.remove("licence");
    }
    metadata
}

/// Two valid rotations, the second to an expired root, which a rotation accepts and the
/// acquisition of any metadata refuses; and rotations not signed by the trusted root, not
/// delegating every role and not to the next version.
fn root_rotations() -> Vec<Document> {
    let keys_1_and_2 = SigningKeySet::new(&[ROOT_KEY_1, ROOT_KEY_2], THRESHOLD_TWO);
    let keys_2_and_3 = SigningKeySet::new(&[ROOT_KEY_2, ROOT_KEY_3], THRESHOLD_TWO);
    let key_2 = SigningKeySet::new(&[ROOT_KEY_2], THRESHOLD_ONE);
    let root_2 = root_metadata(2, ROOT_KEY_2, METADATA_EXPIRES_AT);
    let rotation = |name, version, signer: &SigningKeySet, metadata: &Value| {
        let envelope = signed_text_by(signer, ROOT_PAYLOAD_TYPE, &metadata.to_string());
        Document::new(name, Kind::Root, version, envelope)
    };
    vec![
        rotation("root 2", 2, &keys_1_and_2, &root_2),
        rotation("root 2 signed only by its own key", 2, &key_2, &root_2),
        rotation(
            "root 2 without the licence role",
            2,
            &keys_1_and_2,
            &without_licence_role(root_2.clone()),
        ),
        rotation(
            "root 1 signed again",
            1,
            &keys_1_and_2,
            &root_metadata(1, ROOT_KEY_1, METADATA_EXPIRES_AT),
        ),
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

/// Publishers lists 1 and 2, valid, and two of version 3, one expired and one signed by the
/// `registry` keys.
fn publishers_lists() -> Result<Vec<Document>, serde_json::Error> {
    let roles = NolishidoRoles::seeded();
    let list = |name, version, expires_at, signer: &SigningKeySet| {
        let text = list_text(version, expires_at)?;
        let envelope = signed_text_by(signer, PUBLISHERS_LIST_PAYLOAD_TYPE, &text);
        Ok(Document::new(name, Kind::PublishersList, version, envelope))
    };
    Ok(vec![
        list("list 1", 1, METADATA_EXPIRES_AT, &roles.publishers)?,
        list("list 2", 2, METADATA_EXPIRES_AT, &roles.publishers)?,
        list("list 3, expired", 3, NOW, &roles.publishers)?,
        list(
            "list 3 signed by the registry",
            3,
            METADATA_EXPIRES_AT,
            &roles.registry,
        )?,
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
        ),
        index(
            "index 5 signed by the publishers keys",
            5,
            &roles.publishers,
            index_text(5, METADATA_EXPIRES_AT, 1, pack_1)?,
        ),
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
        sample_pack("pack 3 of a module not built in", 3, "missing-module")?,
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
    /// root version alone.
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

/// What a refused document must leave as it was: the trusted root version and every highest
/// version seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Trusted {
    root: Version,
    seen: HighestVersions,
}

/// Everything the answer to the next document depends on. `accepted` is counted apart from the
/// versions the holder reports as seen, so an acceptance it failed to record still counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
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

    fn present_pack(&self, envelope: &[u8]) -> Option<bool> {
        let (_, list) = self.list.as_ref()?;
        let (_, index) = self.index.as_ref()?;
        let built_in_modules = BTreeSet::from([ModuleId::new(SAMPLE_MODULE.to_owned())]);
        let pack = PackId::new(SAMPLE_PACK_ID.to_owned());
        let request = InstallRequest::new(pack, envelope, &built_in_modules, None);
        let metadata = InstallMetadata::new(&self.trust_roots, list, index);
        let installed = with_fake_algorithms(|algorithms| {
            let ports = InstallPorts::new(algorithms, &AwsLcSha256, &self.seen);
            install(&request, &metadata, &ports)
        });
        Some(installed.is_ok())
    }

    /// The acquisition of one update that starts at the common start time, with no embedded
    /// minimum version.
    fn acquisition(&self) -> AcquisitionContext<'_> {
        AcquisitionContext::new(&self.clock, &self.seen, MinimumVersions::new(None, None))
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
                root: self.trust_roots.primary().root().version(),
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
    /// Whether a refused document left what is trusted as it was, or an accepted one is not below
    /// the highest version of its kind, neither the one seen nor the one accepted before.
    fn follows_the_rule(&self) -> bool {
        if !self.accepted {
            return self.after.trusted == self.before.trusted;
        }
        let kind = self.document.kind;
        [self.before.trusted.seen, self.before.accepted]
            .iter()
            .filter_map(|versions| versions.of(kind))
            .all(|highest| self.document.version >= highest)
    }

    /// This presentation after the documents of `order`, for a failure message.
    fn described(&self, order: &[&str]) -> String {
        let answer = if self.accepted { "accepted" } else { "refused" };
        format!(
            "after {order:?}, {:?} was {answer}; before it: {:?}; after it: {:?}",
            self.document.name, self.before, self.after
        )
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

/// Presents every one of `documents` in every state they reach and describes the first
/// presentation that breaks the rule, with a shortest order that leads to it.
fn first_violation(documents: &[Document]) -> Result<Option<String>, TrustError> {
    let root = nolishido_root_id()?;
    let mut reached = HashSet::from([Holder::new()?.state(&root)?]);
    let mut orders = VecDeque::from([Vec::new()]);
    while let Some(order) = orders.pop_front() {
        for number in 0..documents.len() {
            let Some(presentation) = presented_after(documents, &order, number, &root)? else {
                continue;
            };
            if !presentation.follows_the_rule() {
                let names: Vec<&str> = order
                    .iter()
                    .map(|&earlier| documents[earlier].name)
                    .collect();
                return Ok(Some(presentation.described(&names)));
            }
            if reached.insert(presentation.after) {
                orders.push_back([order.as_slice(), &[number]].concat());
            }
        }
    }
    Ok(None)
}

#[test]
fn refused_document_leaves_no_trace_in_any_order() {
    let documents = documents().expect("the fixture documents are JSON objects");

    let violation = first_violation(&documents)
        .expect("root version 1 is trusted and the versions seen are readable");

    assert!(
        violation.is_none(),
        "a refused document left a trace or an older one was accepted: {violation:?}"
    );
}
