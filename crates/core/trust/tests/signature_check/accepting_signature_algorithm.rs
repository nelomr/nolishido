// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Signature adapter that accepts every signature of its algorithm and records the public key of
//! every call, so a test can show that a check never reached the port.

use std::cell::RefCell;

use nolishido_trust::{AlgorithmId, SignatureAlgorithm};

pub struct AcceptingSignatureAlgorithm {
    id: AlgorithmId,
    called_with: RefCell<Vec<Vec<u8>>>,
}

impl AcceptingSignatureAlgorithm {
    pub fn ed25519() -> Self {
        Self {
            id: AlgorithmId::Ed25519,
            called_with: RefCell::new(Vec::new()),
        }
    }

    /// The public key of every `verify` call so far, in call order.
    pub fn called_with(&self) -> Vec<Vec<u8>> {
        self.called_with.borrow().clone()
    }
}

impl SignatureAlgorithm for AcceptingSignatureAlgorithm {
    fn id(&self) -> AlgorithmId {
        self.id
    }

    fn verify(&self, public_key: &[u8], _message: &[u8], _signature: &[u8]) -> bool {
        self.called_with.borrow_mut().push(public_key.to_vec());
        true
    }
}
