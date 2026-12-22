// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The input is the bytes of a root chain file.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nolishido_fuzz::{LastByteDigest, root_envelope, with_accept_all};
use nolishido_trust::TrustRoots;
use nolishido_updater::{RootChainFile, RootChainFileError, UpdaterError, load_trust_roots};

const SEED: &[u8] = include_bytes!("../seeds/root_chain_file/valid");

/// A chain file holding these bytes.
struct ChainBytes<'a>(&'a [u8]);

impl RootChainFile for ChainBytes<'_> {
    fn read(&self) -> Result<Option<Vec<u8>>, RootChainFileError> {
        Ok(Some(self.0.to_vec()))
    }

    fn replace(&self, _bytes: &[u8]) -> Result<(), RootChainFileError> {
        Ok(())
    }
}

fn call(input: &[u8]) -> Result<(TrustRoots, Vec<Vec<u8>>), UpdaterError> {
    with_accept_all(|algorithms| {
        load_trust_roots(
            &root_envelope(),
            &ChainBytes(input),
            algorithms,
            &LastByteDigest,
        )
    })
}

fn refuse_seed() -> ! {
    eprintln!("root_chain_file: the valid seed is refused");
    std::process::abort();
}

// A refused chain is not an error: the embedded root is kept and the loaded chain is empty.
fn require_accepted_seed() {
    let Ok((_, chain)) = call(SEED) else {
        refuse_seed();
    };
    if chain.len() != 2 {
        refuse_seed();
    }
}

fuzz_target!(init: require_accepted_seed(), |data: &[u8]| {
    let _ = call(data);
});
