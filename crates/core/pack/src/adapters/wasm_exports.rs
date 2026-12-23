// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The wasm exports of the verifier: each takes the host the caller injects and wires the host
//! adapters by hand.

use js_sys::{Object, Reflect, Uint8Array};
use nolishido_trust::{
    AlgorithmId, Host, HostEd25519, HostMlDsa65, HostSha256, MalformedReason, TrustError,
    verify_signature,
};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

use super::pack_validation::{PublisherKeyPair, validate_pack};
use crate::domain::{CatalogError, PackError};

/// Validates a pack envelope against the publisher key pairs (`{ ed25519, mlDsa65 }` objects of
/// `Uint8Array`) with the host's crypto: answers `{ ok: true }` or `{ error: code, at? }`, with
/// `at` only for a catalog refusal.
#[wasm_bindgen(js_name = validatePack)]
#[must_use]
pub fn validate_pack_export(
    envelope: &[u8],
    publisher_keys: Vec<JsValue>,
    threshold: u32,
    host: &Host,
) -> JsValue {
    match validate(envelope, publisher_keys, threshold, host) {
        Ok(()) => answer("ok", JsValue::TRUE),
        Err(PackError::Catalog(error)) => catalog_refusal(&error),
        Err(error) => answer("error", JsValue::from_str(&error.code())),
    }
}

/// Checks one signature over the raw `message` with the host's crypto; an algorithm id other than
/// `ed25519` or `ml-dsa-65` answers `false`.
#[wasm_bindgen(js_name = verifySignature)]
#[must_use]
pub fn verify_signature_export(
    alg: &str,
    public_key: &[u8],
    message: &[u8],
    signature: &[u8],
    host: &Host,
) -> bool {
    AlgorithmId::from_wire_id(alg).is_some_and(|alg| {
        let ed25519 = HostEd25519::new(host.clone());
        let ml_dsa_65 = HostMlDsa65::new(host.clone());
        verify_signature(alg, public_key, message, signature, &[&ed25519, &ml_dsa_65])
    })
}

/// Runs `validate_pack` with the host adapters.
fn validate(
    envelope: &[u8],
    publisher_keys: Vec<JsValue>,
    threshold: u32,
    host: &Host,
) -> Result<(), PackError> {
    let Some(raw_keys) = read_key_pairs(publisher_keys) else {
        return Err(PackError::Trust(TrustError::Malformed(
            MalformedReason::Shape,
        )));
    };
    let pairs: Vec<PublisherKeyPair<'_>> = raw_keys
        .iter()
        .map(|(ed25519, ml_dsa_65)| PublisherKeyPair::new(ed25519, ml_dsa_65))
        .collect();
    let ed25519 = HostEd25519::new(host.clone());
    let ml_dsa_65 = HostMlDsa65::new(host.clone());
    let sha256 = HostSha256::new(host.clone());
    validate_pack(
        envelope,
        &pairs,
        threshold,
        &sha256,
        &[&ed25519, &ml_dsa_65],
    )
}

/// The raw keys of every entry, `None` when an entry is not an object holding `ed25519` and
/// `mlDsa65` as `Uint8Array`.
fn read_key_pairs(entries: Vec<JsValue>) -> Option<Vec<(Vec<u8>, Vec<u8>)>> {
    entries
        .into_iter()
        .map(|entry| {
            Some((
                read_member(&entry, "ed25519")?,
                read_member(&entry, "mlDsa65")?,
            ))
        })
        .collect()
}

/// The bytes of the `Uint8Array` member `name` of `entry`, `None` for anything else.
fn read_member(entry: &JsValue, name: &str) -> Option<Vec<u8>> {
    Reflect::get(entry, &JsValue::from_str(name))
        .ok()?
        .dyn_into::<Uint8Array>()
        .ok()
        .map(|bytes| bytes.to_vec())
}

/// `{ error, at }` of a refused catalog.
pub(super) fn catalog_refusal(error: &CatalogError) -> JsValue {
    object(&[
        ("error", JsValue::from_str(error.code())),
        ("at", JsValue::from_str(&error.at())),
    ])
}

/// A plain object with the one member `key`.
pub(super) fn answer(key: &str, value: JsValue) -> JsValue {
    object(&[(key, value)])
}

/// A plain object with `members`.
pub(super) fn object(members: &[(&str, JsValue)]) -> JsValue {
    let object = Object::new();
    for (name, value) in members {
        // Setting a member on a fresh ordinary object cannot fail.
        drop(Reflect::set(&object, &JsValue::from_str(name), value));
    }
    object.into()
}
