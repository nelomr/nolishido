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
//! shows, its keys included, because they decide who signs the next document, and every version
//! recorded under any key.
//!
//! A document signed by the keys that a rotation puts in place must also be accepted in some order that
//! comes after a higher version signed by the replaced ones, so those hold nothing back.

use std::collections::{HashSet, VecDeque};

use nolishido_trust::{TrustError, TrustRootId, Version};
use serde_json::{Value, json};

use crate::acquired_chain::nolishido_root_id;
use crate::holder_of_trust::{Document, Holder, Kind, NOW, PUBLISHERS, REGISTRY, State};
use crate::publishers_list_payload::publishers_list_text_with_keys;
use crate::registry_index_payload::{ListedPack, registry_index_text};
use crate::sample_pack::{SAMPLE_MODULE, SAMPLE_PACK_ID, sample_manifest};
use crate::signed_envelope::{
    PACK_PAYLOAD_TYPE, PUBLISHERS_LIST_PAYLOAD_TYPE, REGISTRY_INDEX_PAYLOAD_TYPE,
    ROOT_PAYLOAD_TYPE, signed_text_by,
};
use crate::signing_key_set::{SigningKeySet, THRESHOLD_ONE, THRESHOLD_TWO};
use crate::trusted_root::{METADATA_EXPIRES_AT, NolishidoRoles};

/// The expiry of the root metadata every rotation must refuse, one second after that of the valid
/// roots, so a holder that takes it from a refused root shows it.
const REFUSED_ROOT_EXPIRES_AT: u64 = METADATA_EXPIRES_AT + 1;

/// The seeds of the `root` key of root metadata versions 1, 2 and 3.
const ROOT_KEY_1: u8 = 0x11;
const ROOT_KEY_2: u8 = 0x12;
const ROOT_KEY_3: u8 = 0x13;

/// The seeds of the `publishers` key and of the `registry` key that a rotation puts in place of those of
/// root version 1.
const NEW_PUBLISHERS: &[u8] = &[0x23];
const NEW_REGISTRY: &[u8] = &[0x33];

/// The seeds of the keys of the publisher of the packs.
const PACK_PUBLISHER: &[u8] = &[0xa1, 0xa2];

/// The keys of `seeds`, one or two, all of which must sign.
fn all_of(seeds: &[u8]) -> SigningKeySet {
    let threshold = match seeds {
        [_] => THRESHOLD_ONE,
        _ => THRESHOLD_TWO,
    };
    SigningKeySet::new(seeds, threshold)
}

/// The valid document of `kind` with the payload `text`, signed by the keys of the seeds `signers`.
fn signed(
    name: &'static str,
    kind: Kind,
    version: u64,
    signers: &'static [u8],
    text: &str,
) -> Document {
    let payload_type = match kind {
        Kind::Root { .. } => ROOT_PAYLOAD_TYPE,
        Kind::PublishersList { .. } => PUBLISHERS_LIST_PAYLOAD_TYPE,
        Kind::RegistryIndex => REGISTRY_INDEX_PAYLOAD_TYPE,
        Kind::Pack => PACK_PAYLOAD_TYPE,
    };
    Document {
        name,
        kind,
        version: Version::new(version),
        signers,
        envelope: signed_text_by(&all_of(signers), payload_type, text),
        breaks_a_rule: false,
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

/// `metadata` with the keys of the seeds `publishers` and `registry` in those roles.
fn with_metadata_keys(mut metadata: Value, publishers: &[u8], registry: &[u8]) -> Value {
    metadata["roles"]["publishers"] = Value::Object(all_of(publishers).listed());
    metadata["roles"]["registry"] = Value::Object(all_of(registry).listed());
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

/// Three valid rotations: two to version 2, one that keeps the delegated keys and one that replaces the
/// `publishers` and `registry` keys, and one to an expired root, which a rotation accepts and the
/// acquisition of any metadata refuses; and rotations not signed by the trusted root, not
/// delegating every role, not to the next version and carrying a registry location. The last keeps
/// the trusted delegated keys, so that location is all it has wrong.
fn root_rotations() -> Vec<Document> {
    const KEYS_1_AND_2: &[u8] = &[ROOT_KEY_1, ROOT_KEY_2];
    let root_2 = root_metadata(2, ROOT_KEY_2, METADATA_EXPIRES_AT);
    let refused_root_2 = refused_root_metadata(2, ROOT_KEY_2);
    let new_keys = Kind::Root {
        publishers: NEW_PUBLISHERS,
        registry: NEW_REGISTRY,
    };
    let rotation = |name, version, signers, metadata: &Value| {
        let kept_keys = Kind::Root {
            publishers: PUBLISHERS,
            registry: REGISTRY,
        };
        signed(name, kept_keys, version, signers, &metadata.to_string())
    };
    vec![
        rotation("root 2", 2, KEYS_1_AND_2, &root_2),
        signed(
            "root 2 with new publishers and registry keys",
            new_keys,
            2,
            KEYS_1_AND_2,
            &with_metadata_keys(root_2, NEW_PUBLISHERS, NEW_REGISTRY).to_string(),
        ),
        rotation(
            "root 2 signed only by its own key",
            2,
            &[ROOT_KEY_2],
            &refused_root_2,
        )
        .breaking_a_rule(),
        rotation(
            "root 2 without the licence role",
            2,
            KEYS_1_AND_2,
            &without_licence_role(refused_root_2.clone()),
        )
        .breaking_a_rule(),
        rotation(
            "root 1 signed again",
            1,
            KEYS_1_AND_2,
            &refused_root_metadata(1, ROOT_KEY_1),
        )
        .breaking_a_rule(),
        rotation(
            "root 2 with a registry location",
            2,
            KEYS_1_AND_2,
            &with_registry_location(root_metadata(2, ROOT_KEY_2, REFUSED_ROOT_EXPIRES_AT)),
        )
        .breaking_a_rule(),
        rotation(
            "root 3, expired",
            3,
            &[ROOT_KEY_2, ROOT_KEY_3],
            &root_metadata(3, ROOT_KEY_3, NOW),
        ),
    ]
}

/// The text of the publishers list `version` expiring at `expires_at`.
fn list_text(version: u64, expires_at: u64) -> Result<String, serde_json::Error> {
    let mut list: Value =
        serde_json::from_str(&publishers_list_text_with_keys(&all_of(PACK_PUBLISHER)))?;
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

/// Publishers lists 1 and 2, valid; another version 1, valid, signed by the new `publishers` key; and
/// two of version 3, one expired and one forged: signed by the `registry` key under the key id of the
/// `publishers` key, so only the signature itself is wrong.
fn publishers_lists() -> Result<Vec<Document>, serde_json::Error> {
    let list = |name, version, expires_at, signers| {
        let kind = Kind::PublishersList {
            pack_publisher: PACK_PUBLISHER,
        };
        let text = list_text(version, expires_at)?;
        Ok(signed(name, kind, version, signers, &text))
    };
    let by_registry = list(
        "list 3 forged by the registry",
        3,
        METADATA_EXPIRES_AT,
        REGISTRY,
    )?;
    let forged = Document {
        envelope: claiming_the_key_of(&all_of(PUBLISHERS), &by_registry.envelope)?,
        ..by_registry
    };
    Ok(vec![
        list("list 1", 1, METADATA_EXPIRES_AT, PUBLISHERS)?,
        list("list 2", 2, METADATA_EXPIRES_AT, PUBLISHERS)?,
        list(
            "list 1 signed by the new key",
            1,
            METADATA_EXPIRES_AT,
            NEW_PUBLISHERS,
        )?,
        list("list 3, expired", 3, NOW, PUBLISHERS)?.breaking_a_rule(),
        forged.breaking_a_rule(),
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
/// can reach its own checks; another version 1, valid, signed by the new `registry` key; an expired one
/// and one signed by the `publishers` keys.
fn registry_indexes(packs: &[Document; 3]) -> Result<Vec<Document>, serde_json::Error> {
    const VALID: u64 = METADATA_EXPIRES_AT;
    let [pack_1, pack_2, pack_3] = packs;
    let index = |name, version, signers, text: String| {
        signed(name, Kind::RegistryIndex, version, signers, &text)
    };
    Ok(vec![
        index(
            "index 1 of list 1 and pack 2",
            1,
            REGISTRY,
            index_text(1, VALID, 1, pack_2)?,
        ),
        index(
            "index 2 of list 1 and pack 1",
            2,
            REGISTRY,
            index_text(2, VALID, 1, pack_1)?,
        ),
        index(
            "index 3 of list 2 and pack 3",
            3,
            REGISTRY,
            index_text(3, VALID, 2, pack_3)?,
        ),
        index(
            "index 1 of list 1 and pack 1, signed by the new key",
            1,
            NEW_REGISTRY,
            index_text(1, VALID, 1, pack_1)?,
        ),
        index(
            "index 4, expired",
            4,
            REGISTRY,
            index_text(4, NOW, 1, pack_1)?,
        )
        .breaking_a_rule(),
        index(
            "index 5 signed by the publishers keys",
            5,
            PUBLISHERS,
            index_text(5, VALID, 1, pack_1)?,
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
    let mut manifest = sample_manifest()?;
    manifest.insert("version".to_owned(), json!(version));
    manifest.insert("required_modules".to_owned(), json!([module]));
    let text = Value::Object(manifest).to_string();
    Ok(signed(name, Kind::Pack, version, PACK_PUBLISHER, &text))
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

/// One document presented after an order of others.
struct Presentation<'a> {
    document: &'a Document,
    accepted: bool,
    /// The floor of the keys current before it.
    floor: Option<Version>,
    /// Whether a key replaced before it had signed a higher version of its kind.
    below_a_replaced_key: bool,
    before: State,
    after: State,
}

impl Presentation<'_> {
    /// What is wrong with this presentation, or `None`: a refused document must leave what is
    /// trusted as it was, and an accepted one must be valid and not below the floor of the keys that
    /// were the current ones for its kind.
    fn violation(&self) -> Option<String> {
        if self.accepted && self.document.breaks_a_rule {
            Some("was accepted though it breaks a rule".to_owned())
        } else if self.accepted {
            let version = self.document.version;
            self.floor
                .filter(|&floor| version < floor)
                .map(|floor| format!("was accepted at {version:?}, below {floor:?}"))
        } else {
            let (before, after) = (&self.before.trusted, &self.after.trusted);
            (before != after)
                .then(|| format!("was refused and changed {:?}", before.changes_to(after)))
        }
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
    let mut holder = Holder::after(root, documents, order)?;
    let before = holder.state();
    let floor = holder.floor(document.kind)?;
    let below_a_replaced_key = holder.is_below_a_replaced_key(document);
    let Some(accepted) = holder.present(number, document) else {
        return Ok(None);
    };
    Ok(Some(Presentation {
        document,
        accepted,
        floor,
        below_a_replaced_key,
        before,
        after: holder.state(),
    }))
}

/// What the walk over every order found.
#[derive(Default)]
struct Walk {
    /// The numbers of the documents accepted in at least one order.
    accepted: HashSet<usize>,
    /// The numbers of those accepted in at least one order in which a key replaced before had signed a
    /// higher version of the same kind.
    accepted_below_a_replaced_key: HashSet<usize>,
    /// The first presentation with something wrong, after a shortest order that leads to it.
    violation: Option<String>,
}

impl Walk {
    /// Counts the document numbered `number` when its `presentation` was accepted.
    fn count(&mut self, number: usize, presentation: &Presentation<'_>) {
        if !presentation.accepted {
            return;
        }
        self.accepted.insert(number);
        if presentation.below_a_replaced_key {
            self.accepted_below_a_replaced_key.insert(number);
        }
    }
}

/// Presents every one of `documents` in every state they reach, up to the first presentation with
/// something wrong.
fn walk(documents: &[Document]) -> Result<Walk, TrustError> {
    let root = nolishido_root_id()?;
    let mut walk = Walk::default();
    let mut reached = HashSet::from([Holder::new(&root)?.state()]);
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
            walk.count(number, &presentation);
            if reached.insert(presentation.after) {
                orders.push_back([order.as_slice(), &[number]].concat());
            }
        }
    }
    Ok(walk)
}

/// The names of the `documents` that are `expected` in `accepted` and are not there.
fn missing_from(
    accepted: &HashSet<usize>,
    documents: &[Document],
    expected: impl Fn(&Document) -> bool,
) -> Vec<&'static str> {
    documents
        .iter()
        .enumerate()
        .filter(|(number, document)| expected(document) && !accepted.contains(number))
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
    let never_accepted = missing_from(&walk.accepted, &documents, |document| {
        !document.breaks_a_rule
    });
    assert!(
        never_accepted.is_empty(),
        "valid documents accepted in no order: {never_accepted:?}"
    );
    let held_back = missing_from(
        &walk.accepted_below_a_replaced_key,
        &documents,
        |document| [NEW_PUBLISHERS, NEW_REGISTRY].contains(&document.signers),
    );
    assert!(
        held_back.is_empty(),
        "documents of the new keys held back by a version of a replaced key: {held_back:?}"
    );
}
