// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The 32 bytes of a signing key from its short seed, with SHA-512 through `aws-lc-rs`.

use aws_lc_rs::digest::{SHA512, digest};
use zeroize::zeroize_stack;

/// More than the hash takes of the stack: 1,440 bytes at most when it was measured.
const HASH_STACK: usize = 2_048;

/// Fills `key` with the first half of the SHA-512 (FIPS 180-4) of `seed`.
///
/// The library gives the hash in a value that is not wiped, so the stack that it used is overwritten,
/// as far as the compiler lets it.
pub(crate) fn fill_short_seed_key(seed: &[u8; 16], key: &mut [u8; 32]) {
    hash_into(seed, key);
    zeroize_stack::<HASH_STACK>();
}

/// Hashes `seed` and keeps the first 32 bytes in `key`. Never inlined: the hash has to be in a stack
/// frame below that of the caller, which is what the caller overwrites.
#[inline(never)]
fn hash_into(seed: &[u8; 16], key: &mut [u8; 32]) {
    let hash = digest(&SHA512, seed);
    for (byte, hashed) in key.iter_mut().zip(hash.as_ref()) {
        *byte = *hashed;
    }
}
