// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// The media types an asset may have.
const ASSET_MEDIA_TYPES: [&str; 4] = ["image/png", "image/jpeg", "image/webp", "image/svg+xml"];

/// Whether `media_type` is, letter by letter, one of [`ASSET_MEDIA_TYPES`].
pub(crate) fn is_asset_media_type(media_type: &str) -> bool {
    ASSET_MEDIA_TYPES.contains(&media_type)
}
