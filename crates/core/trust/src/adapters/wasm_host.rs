// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The host the caller injects into the wasm verifier, and the reading of its JavaScript answers.

use js_sys::Uint8Array;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

use super::host_answer::HostAnswer;

#[wasm_bindgen]
extern "C" {
    /// The host object the caller passes into each call: `verifyEd25519`, `verifyMlDsa65` and
    /// `sha256`, every argument a `Uint8Array`.
    #[derive(Debug, Clone)]
    pub type Host;

    /// `verifyEd25519(publicKey, message, signature)`; a throw is caught.
    #[wasm_bindgen(method, catch, js_name = verifyEd25519)]
    pub(crate) fn verify_ed25519(
        this: &Host,
        public_key: &[u8],
        message: &[u8],
        signature: &[u8],
    ) -> Result<JsValue, JsValue>;

    /// `verifyMlDsa65(publicKey, message, signature)`; a throw is caught.
    #[wasm_bindgen(method, catch, js_name = verifyMlDsa65)]
    pub(crate) fn verify_ml_dsa_65(
        this: &Host,
        public_key: &[u8],
        message: &[u8],
        signature: &[u8],
    ) -> Result<JsValue, JsValue>;

    /// `sha256(data)`; a throw is caught.
    #[wasm_bindgen(method, catch, js_name = sha256)]
    pub(crate) fn sha256(this: &Host, data: &[u8]) -> Result<JsValue, JsValue>;
}

/// Reads a host answer: a throw is `Thrown`, a primitive boolean is `Boolean`, a `Uint8Array`
/// is `Bytes`, anything else is `Other`.
pub(crate) fn read_host_answer(answer: Result<JsValue, JsValue>) -> HostAnswer {
    let Ok(value) = answer else {
        return HostAnswer::Thrown;
    };
    if let Some(boolean) = value.as_bool() {
        return HostAnswer::Boolean(boolean);
    }
    value
        .dyn_into::<Uint8Array>()
        .map_or(HostAnswer::Other, |bytes| HostAnswer::Bytes(bytes.to_vec()))
}
