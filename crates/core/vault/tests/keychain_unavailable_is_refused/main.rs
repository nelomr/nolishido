// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Vault requirement "Keychain unavailable is refused" (G30 S7), through `Vault`'s public
//! `KeyProvider` API with this area's always-failing keychain and the real `AwsLcRandomBytes` (no
//! `RandomBytes` fake: the trait is sealed, G30 H1). Covered: scenario "Unavailable keychain gives
//! no key".

mod failing_keychain;
mod unavailable_keychain_gives_no_key;
