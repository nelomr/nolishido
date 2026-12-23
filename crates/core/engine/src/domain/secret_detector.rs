// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// A search for the secrets of one kind, which a build gives to its [`InputGuard`](crate::InputGuard).
///
/// It is a function with the id of the module it comes from, so a module can offer one without a
/// dependency on this crate.
pub struct SecretDetector {
    module_id: String,
    finds_secret: Box<dyn Fn(&str) -> bool + Send + Sync>,
}

impl SecretDetector {
    /// The detector of the module `module_id`, which finds a secret in a text when `finds_secret` says so.
    ///
    /// The function is given the text as it was written and, when that holds control characters or
    /// others that show nothing, white space apart, also a copy without them. The copy joins what only such
    /// a character separated.
    #[must_use]
    pub fn new(
        module_id: &str,
        finds_secret: impl Fn(&str) -> bool + Send + Sync + 'static,
    ) -> Self {
        Self {
            module_id: module_id.to_owned(),
            finds_secret: Box::new(finds_secret),
        }
    }

    pub(super) fn module_id(&self) -> &str {
        &self.module_id
    }

    pub(super) fn finds_secret_in(&self, text: &str) -> bool {
        (self.finds_secret)(text)
    }
}
