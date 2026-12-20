// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// A release manifest target key: `<os>-<arch>` in lowercase alphanumerics or `_`, as the updater plugin
/// names the running platform.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub struct TargetKey(String);

impl TargetKey {
    /// Parses `text` as a target key, `None` when it is not `<os>-<arch>` (exactly one `-`) in
    /// lowercase alphanumerics or `_`; each caller maps `None` to its own refusal.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (os, arch) = text.split_once('-')?;
        (is_key_part(os) && is_key_part(arch)).then(|| Self(text.to_owned()))
    }
}

/// Whether `part` is a non-empty run of lowercase ASCII letters, digits and `_`.
fn is_key_part(part: &str) -> bool {
    !part.is_empty()
        && part
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}
