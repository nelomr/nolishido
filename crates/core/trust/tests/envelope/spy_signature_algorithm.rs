// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Spy signature algorithm (design.md, G8): answers as the fake signature algorithm and records
//! the public key of every call, so a test can show that a key never reached the port.

use std::cell::RefCell;

use nolishido_trust::{AlgorithmId, SignatureAlgorithm};

use crate::fake_signature_algorithm::FakeSignatureAlgorithm;

pub struct SpySignatureAlgorithm {
    fake: FakeSignatureAlgorithm,
    called_with: RefCell<Vec<Vec<u8>>>,
}

impl SpySignatureAlgorithm {
    pub fn new(fake: FakeSignatureAlgorithm) -> Self {
        Self {
            fake,
            called_with: RefCell::new(Vec::new()),
        }
    }

    /// The fake this spy answers as, to sign envelopes it would accept.
    pub fn fake(&self) -> &FakeSignatureAlgorithm {
        &self.fake
    }

    /// The public key of every `verify` call so far, in call order.
    pub fn called_with(&self) -> Vec<Vec<u8>> {
        self.called_with.borrow().clone()
    }
}

impl SignatureAlgorithm for SpySignatureAlgorithm {
    fn id(&self) -> AlgorithmId {
        self.fake.id()
    }

    fn verify(&self, public_key: &[u8], message: &[u8], signature: &[u8]) -> bool {
        self.called_with.borrow_mut().push(public_key.to_vec());
        self.fake.verify(public_key, message, signature)
    }
}
