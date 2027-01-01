// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! The keychain item of a known signing key made with a short seed. The seed is the bytes 1 to 16, and the
//! 32 bytes of the key are the first half of their SHA-512 (FIPS 180-4), calculated with another
//! implementation. The item is written here letter by letter, independently of the vault's writer.

/// The text of the item of the signing key `first` with that short seed.
pub fn known_short_seed_item() -> String {
    concat!(
        r#"{"v":1,"algorithm":"ed25519-from-sha512-half","name":"first","seed":"AQIDBAUGBwgJCgsMDQ4PEA==","#,
        r#""public_key":"AfpT+lp+d3mPiC7OILGrwAuzWKnlWiAtDQZ2vQzjemM="}"#
    )
    .to_owned()
}
