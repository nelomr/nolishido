// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/**
 * The raw public keys of one publisher key (the Rust `PublisherKeyPair`, G106): named members, since the
 * two keys have the same type and must not be swapped silently.
 */
export type PublisherKeyPair = { readonly ed25519: Uint8Array; readonly mlDsa65: Uint8Array };
