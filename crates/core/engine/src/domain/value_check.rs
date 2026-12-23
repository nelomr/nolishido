// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0.
// If a copy of the MPL was not distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

/// Whether a text is a genuine value of a kind, given the id of the kind and the text.
type KindCheck = dyn Fn(&str, &str) -> bool + Send + Sync;

/// A check of whether a text is a genuine value of a kind, beyond the form that the catalog asks for, which
/// a build gives to its [`Engine`](crate::Engine).
///
/// It is a function with the id of the module it comes from, so a module can offer one without a dependency
/// on this crate. The engine asks it only about the packs that require that module, since a kind belongs to
/// its pack: another pack may give the same name to something else.
pub struct ValueCheck {
    module_id: String,
    is_genuine: Box<KindCheck>,
}

impl ValueCheck {
    /// The check of the module `module_id`, where `is_genuine` is given the id of a kind and a text, and
    /// says whether the text is genuine.
    ///
    /// It has to be true for a kind that it does not know. So a pack that adds or renames a kind that has
    /// to be checked has to require a new module id: a build with the old check then refuses the pack,
    /// where otherwise it would let every value of that kind pass.
    #[must_use]
    pub fn new(
        module_id: &str,
        is_genuine: impl Fn(&str, &str) -> bool + Send + Sync + 'static,
    ) -> Self {
        Self {
            module_id: module_id.to_owned(),
            is_genuine: Box::new(is_genuine),
        }
    }

    /// The id of the module of the check.
    #[must_use]
    pub fn module_id(&self) -> &str {
        &self.module_id
    }

    /// Whether `text` is a genuine value of `kind`.
    pub(super) fn is_genuine(&self, kind: &str, text: &str) -> bool {
        (self.is_genuine)(kind, text)
    }
}
