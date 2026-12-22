// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The input is the bytes of a root chain file.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nolishido_fuzz::{LastByteDigest, require_accepted_seeds, root_envelope, with_accept_all};
use nolishido_trust::TrustRoots;
use nolishido_updater::{RootChainFile, RootChainFileError, UpdaterError, load_trust_roots};

const SEEDS: [(&str, &[u8]); 2] = [
    ("valid", include_bytes!("../seeds/root_chain_file/valid")),
    (
        "threshold_two",
        include_bytes!("../seeds/root_chain_file/threshold_two"),
    ),
];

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

// A refused chain is not an error: the embedded root is kept and the loaded chain is empty.
fn loads_both_envelopes(seed: &[u8]) -> bool {
    call(seed).is_ok_and(|(_, chain)| chain.len() == 2)
}

fuzz_target!(
    init: require_accepted_seeds("root_chain_file", &SEEDS, loads_both_envelopes),
    |data: &[u8]| {
        let _ = call(data);
    }
);
